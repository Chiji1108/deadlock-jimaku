// 回復を確かめる再送とキーの切り替えは、全翻訳先で合計 2 回まで。
// 1 言語だけの一時的な制限なら 0.7 秒、1.5 秒待つ。複数なら 1 言語で回復を確かめた後に残りを 1 回ずつ送る。
const WAITS = [700, 1500];
const MAX_WAIT = 2200;
// アプリが待つ 9 秒のうち、往復・認証・精算に 1.5 秒を残す。
const DEADLINE = 7500;

export function retryAfterMs(value: string | null, now: number) {
  if (!value) return 0;
  if (/^\d+$/.test(value)) return Number(value) * 1000;
  const until = Date.parse(value);
  return Number.isNaN(until) ? 0 : Math.max(0, until - now);
}

export function translationRetries(timeout: number, started = Date.now(), clock = Date.now) {
  let left = WAITS.length;
  function take() {
    if (left === 0) return false;
    left--;
    return true;
  }

  function schedule(attempt: number, retryAfter: string | null, waited: number, now = clock()) {
    const wait = WAITS[attempt];
    if (!left || wait === undefined) return;
    const delay = Math.max(wait, retryAfterMs(retryAfter, now));
    const elapsed = now - started;
    if (waited + delay > MAX_WAIT || elapsed + delay + timeout > DEADLINE) return;
    return take() ? delay : undefined;
  }

  // 複数キーを順に試す場合も同じ上限に含める。待ち時間の指定があるなら、すぐには再送しない。
  function rotate(res: Response) {
    const now = clock();
    return retryAfterMs(res.headers.get("Retry-After"), now) === 0 && now - started + timeout <= DEADLINE && take();
  }
  // 同時に断られたら 1 言語で回復を確認し、成功した場合だけ残りも 1 回ずつ送る。
  // 新たな確認用の文は送らず、配信者が実際に選んだ翻訳先への要求を使う。
  let probe: Promise<Response | undefined> | undefined;
  let shared = false;
  type Send = (rotate: (response: Response) => boolean) => Promise<Response | undefined>;
  type Sleep = (ms: number) => Promise<void>;
  async function retryOne(busy: Response, send: Send, wait: Sleep) {
    let res: Response | undefined = busy;
    let waited = 0;
    for (let attempt = 0; res?.status === 429; attempt++) {
      if (attempt > 0 && shared) break;
      const delay = schedule(attempt, res.headers.get("Retry-After"), waited);
      if (delay === undefined) break;
      waited += delay;
      await wait(delay);
      res = await send(rotate);
    }
    return res;
  }

  async function request(send: Send, wait: Sleep) {
    const res = await send(rotate);
    if (res?.status !== 429) return res;
    const now = clock();
    const hold = retryAfterMs(res.headers.get("Retry-After"), now);
    if (hold > MAX_WAIT) return res;
    if (!probe) {
      probe = retryOne(res, send, wait);
      return probe;
    }
    shared = true;
    if (!(await probe)?.ok) return res;
    const remaining = Math.max(0, now + hold - clock());
    if (clock() - started + remaining + timeout > DEADLINE) return res;
    if (remaining) await wait(remaining);
    return send(() => false);
  }
  return { schedule, rotate, request };
}
