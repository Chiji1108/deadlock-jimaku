//! 無料ベータの資格情報。生の鍵・コード・署名付きセッションは OS の資格情報ストアの中だけに置く。
//! beta は 0.14 と同じ場所。beta-recovery は復帰にだけ使い、字幕の API や操作パネルには渡さない。

use anyhow::{Result, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{KeyState, Slot, get, put};
use crate::relay::is_session;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Session,
    Recovery,
}

impl Entry {
    fn slot(self) -> Slot {
        match self {
            Self::Session => Slot::Beta,
            Self::Recovery => Slot::Recovery,
        }
    }
}

pub(crate) trait Vault: Clone + Send + 'static {
    fn get(&self, entry: Entry) -> Result<Option<String>>;
    fn put(&self, entry: Entry, value: &str) -> Result<()>;
}

#[derive(Clone, Copy)]
pub(crate) struct Keyring;

impl Vault for Keyring {
    fn get(&self, entry: Entry) -> Result<Option<String>> {
        if cfg!(test) {
            return Ok(None);
        }
        Ok(get(entry.slot())?)
    }

    fn put(&self, entry: Entry, value: &str) -> Result<()> {
        ensure!(!cfg!(test), "test must use its own credential store");
        put(entry.slot(), value)
    }
}

pub(crate) fn device_key() -> Result<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("randomness unavailable"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// 登録を始めた段階では未確定。応答を失ったら、同じ端末鍵で登録だけをやり直せる。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Proof {
    Legacy(String),
    Registering(String),
    Device(String),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Recovery {
    pub root: String,
    pub proof: Proof,
    /// 別の利用者のセッションが手動で置かれていたら、それをこの鍵で上書きしない。
    /// 置き換え途中にアプリが終了しても再開できるように、直前の署名付きセッションの印も含める。
    sessions: Vec<String>,
}

fn fingerprint(session: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(session))
}

impl Recovery {
    pub(crate) fn new(root: &str, proof: Proof) -> Self {
        Self {
            root: root.to_owned(),
            proof,
            sessions: vec![],
        }
    }

    pub(crate) fn read(value: &str) -> Result<Self> {
        let parsed: Self = serde_json::from_str(value)?;
        let valid = match &parsed.proof {
            Proof::Legacy(code) => !code.is_empty() && !is_session(code),
            Proof::Device(key) | Proof::Registering(key) => {
                key.len() == 43
                    && URL_SAFE_NO_PAD
                        .decode(key)
                        .is_ok_and(|bytes| bytes.len() == 32)
            }
        };
        ensure!(
            valid && !parsed.root.is_empty() && parsed.sessions.len() <= 2,
            "invalid recovery record"
        );
        Ok(parsed)
    }

    pub(crate) fn confirmed(&self) -> bool {
        !matches!(self.proof, Proof::Registering(_))
    }

    pub(crate) fn matches(&self, value: &str) -> bool {
        if is_session(value) {
            self.sessions.contains(&fingerprint(value))
        } else {
            matches!(&self.proof,Proof::Legacy(code) if code == value)
        }
    }

    pub(crate) fn bind(&mut self, token: &str, previous: Option<&str>) {
        if let Proof::Registering(key) = &self.proof {
            self.proof = Proof::Device(key.clone());
        }
        self.sessions = vec![fingerprint(token)];
        if let Some(old) = previous.filter(|t| is_session(t) && *t != token) {
            self.sessions.push(fingerprint(old));
        }
    }
}

fn recovery_state() -> KeyState {
    let result = Keyring
        .get(Entry::Recovery)
        .and_then(|v| v.map(|v| Recovery::read(&v)).transpose());
    match result {
        Ok(Some(record)) if record.confirmed() => KeyState::Saved,
        Ok(_) => KeyState::Missing,
        Err(_) => KeyState::Unreadable {
            reason: "beta-recovery".into(),
        },
    }
}

pub(super) fn recoverable() -> bool {
    !cfg!(test) && matches!(recovery_state(), KeyState::Saved)
}

pub(super) fn state() -> KeyState {
    if cfg!(test) {
        return KeyState::Missing;
    }
    match Keyring.get(Entry::Session) {
        Ok(Some(_)) => KeyState::Saved,
        Ok(None) => recovery_state(),
        Err(_) => KeyState::Unreadable {
            reason: "beta".into(),
        },
    }
}
