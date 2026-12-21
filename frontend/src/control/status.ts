import type { LiveStatus } from "../generated/LiveStatus";
import type { ScreenStatus } from "../generated/ScreenStatus";
import { copy } from "./copy";
import type { BetaRefusal } from "../generated/BetaRefusal";
import type { MicError } from "../generated/MicError";
import type { TranscriptionError } from "../generated/TranscriptionError";
import { PROVIDER_NAMES } from "../lib/engines";
import { ui } from "../lib/locale.svelte";

export function chromeProblem(status?: LiveStatus) {
  switch (status?.state) {
    case "closed":
      return copy.status.chromeClosed;
    case "unreachable":
      return copy.status.chromeUnreachable;
    case "crashed":
      return copy.status.chromeCrashed;
    case "missing":
      return copy.status.needChrome;
    case "blocked":
      return status.detail ?? copy.status.paused;
    case "failed":
      return status.detail ?? copy.status.stopped;
    default:
      return undefined;
  }
}

/** 字幕が止まった理由を文にする（サーバーは種類と中身だけを返す） */
export function transcriptionErrorText(e: TranscriptionError): string {
  switch (e.code) {
    case "missingKey":
      return copy.status.missingKey(copy.engines.keyNames([e.provider]));
    case "betaLimit":
      return copy.status.dailyLimit(copy.status.resetTime);
    case "betaRecovery":
      return copy.status.betaRecovery;
    case "betaStorage":
      return copy.status.betaStorage;
    case "betaBusy":
      return copy.status.betaBusy;
    case "betaRefused":
      return copy.status.betaOff;
    case "betaOutdated":
      return copy.status.betaUpdate;
    case "invalidKey":
      return copy.status.invalidKey(PROVIDER_NAMES[e.provider]);
    case "inputEnded":
      return copy.status.audioLost;
    case "microphone":
      return micErrorText(e);
    case "failed":
      return copy.status.failure(e.detail);
    case "crashed":
      return copy.status.crash(e.detail);
    default:
      return unknown(e);
  }
}

function micErrorText(e: MicError): string {
  switch (e.problem) {
    case "listFailed":
      return copy.status.deviceList(e.detail);
    case "noDevices":
      return copy.status.noDevice;
    case "notFound":
      return copy.status.missingDevice(e.name);
    case "noDefault":
      return copy.status.noDefault;
    default:
      return unknown(e);
  }
}

/** 種類を足したら、ここで型エラーになる（版の違うサーバーから届いたときは中身を出す） */
const unknown = (e: never) => copy.status.unknown(JSON.stringify(e));

/** ベータのコードをもらえなかった理由を文にする */
export function betaRefusalText(e: BetaRefusal): string {
  switch (e.error) {
    case "storage":
      return copy.beta.permission;
    case "recovery":
      return copy.status.betaRecovery;
    case "revoked":
      return copy.status.betaOff;
    case "busy":
      return copy.status.betaBusy;
    case "closed":
      return copy.status.closed;
    case "tooMany":
      return copy.status.tooMany;
    case "full":
      return copy.status.full;
    case "unreachable":
      return copy.status.unavailable(e.detail);
    default:
      return unknown(e);
  }
}

/** ベータのコードで断られて、Chrome の作り方で続けていることを知らせる文 */
export function fallbackText(e: TranscriptionError, ownKeys: boolean): string {
  // 端末の資格情報を復元できないときは、再起動だけで戻るとは案内しない。
  if (e.code === "betaRecovery" || e.code === "betaStorage" || e.code === "betaBusy") {
    return transcriptionErrorText(e);
  }
  // 古い版は、始め直しても戻らない（更新が要る）
  if (e.code === "betaOutdated") {
    const how = ownKeys ? copy.status.withKeys : copy.status.withChrome;
    return copy.status.outdated(how);
  }
  const reason =
    e.code === "betaLimit" ? copy.status.exhausted(copy.status.resetTime) : copy.status.betaPaused;
  const how = ownKeys ? copy.status.billing : copy.status.continuing;
  return copy.status.fallback(reason, how);
}

/** 「11/10（月）12:00」 */
export function dateTime(ms: number): string {
  return new Intl.DateTimeFormat(ui.locale, {
    month: "numeric",
    day: "numeric",
    weekday: "short",
    hour: "2-digit",
    minute: "2-digit",
  }).format(ms);
}

/** OBS から絵をもらえない理由。OBS の話でなければ undefined */
export function obsProblem(status: ScreenStatus): string | undefined {
  switch (status.state) {
    case "noObs":
      return copy.obs.noObs;
    case "obsPassword":
      return copy.obs.wrongPassword;
    case "noInput":
      return copy.obs.noInput;
    case "failed":
      return copy.obs.failed(status.detail);
  }
}
