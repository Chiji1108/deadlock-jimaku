//! 画面が呼ぶ関数の登録（DESIGN.md 10 章）。名前と、入力・出力の型を 1 か所で決め、その一覧を
//! TypeScript に書き出す（`frontend/src/generated/Api.ts`）。画面は、この一覧にある名前と型でしか呼べない

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ts_rs::TS;

use crate::store::Store;

/// 呼び出しの失敗。状態コードと、画面にそのまま出す説明
pub type Failure = (StatusCode, String);

/// 500 にする。説明は、エラーをたどった全文
pub fn internal(e: anyhow::Error) -> Failure {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
}

#[derive(Default)]
pub struct Rpc {
    router: Router<Arc<Store>>,
    #[cfg(test)]
    calls: Vec<(&'static str, export::Describe)>,
}

impl Rpc {
    /// `POST /<name>` を足す。本文は入力の JSON（入力がなければ `null`）で、返事は出力の JSON
    pub fn call<In, Out, Fut>(
        mut self,
        name: &'static str,
        handler: impl Fn(Arc<Store>, In) -> Fut + Clone + Send + Sync + 'static,
    ) -> Self
    where
        In: DeserializeOwned + TS + Send + 'static,
        Out: Serialize + TS + 'static,
        Fut: Future<Output = Result<Out, Failure>> + Send,
    {
        let route = post(
            move |State(store): State<Arc<Store>>, Json(input): Json<In>| async move {
                handler(store, input).await.map(Json)
            },
        );
        self.router = self.router.route(&format!("/{name}"), route);
        #[cfg(test)]
        self.calls.push((name, export::describe::<In, Out>));
        self
    }

    pub fn into_router(self) -> Router<Arc<Store>> {
        self.router
    }
}

/// 一覧を TypeScript に書き出す（ts-rs の型と同じく、テストで作る）
#[cfg(test)]
mod export {
    use std::collections::BTreeMap;
    use std::fmt::Write;

    use ts_rs::{Config, Dependency, TS, TypeVisitor};

    use super::Rpc;

    /// 入力と出力の型を TypeScript で書き、その中に出てくる型を `imports` に足す
    pub type Describe = fn(&Config, &mut Imports) -> (String, String);

    /// 型の名前から、その型のファイル（拡張子なし）
    pub type Imports = BTreeMap<String, String>;

    pub fn describe<In: TS + 'static, Out: TS + 'static>(
        cfg: &Config,
        imports: &mut Imports,
    ) -> (String, String) {
        let mut named = Named(cfg, imports);
        named.visit::<In>();
        named.visit::<Out>();
        (In::name(cfg), Out::name(cfg))
    }

    /// 名前のある型（ts-rs がファイルに書き出す型）を、入れ物の中まで拾う
    struct Named<'a>(&'a Config, &'a mut Imports);

    impl TypeVisitor for Named<'_> {
        fn visit<T: TS + 'static + ?Sized>(&mut self) {
            if let Some(found) = Dependency::from_ty::<T>(self.0) {
                let file = found.output_path.with_extension("");
                self.1.insert(found.ts_name, file.display().to_string());
            }
            T::visit_generics(self);
        }
    }

    impl Rpc {
        pub fn typescript(&self) -> String {
            // 回の番号（i64）などは、画面では number で持つ（`Session` の `id` と同じ）
            let cfg = Config::from_env().with_large_int("number");
            let mut imports = Imports::new();
            let calls: Vec<_> = self
                .calls
                .iter()
                .map(|(name, describe)| (name, describe(&cfg, &mut imports)))
                .collect();

            let mut out = String::from(
                "// crates/core/src/rpc.rs が作る（`cargo test`）。手で書き換えない\n",
            );
            for (name, file) in &imports {
                writeln!(out, "import type {{ {name} }} from \"./{file}\";").unwrap();
            }
            out.push_str(
                "\n/** 画面が呼べる関数。名前ごとの、入力と出力の型 */\nexport type Api = {\n",
            );
            for (name, (input, output)) in &calls {
                writeln!(out, "  {name}: {{ input: {input}; output: {output} }};").unwrap();
            }
            out.push_str("};\n\n/** `Api` の名前の一覧 */\nexport const CALLS = [\n");
            for (name, _) in &calls {
                writeln!(out, "  \"{name}\",").unwrap();
            }
            out.push_str("] as const satisfies readonly (keyof Api)[];\n");
            out
        }
    }
}
