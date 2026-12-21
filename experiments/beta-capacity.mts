// Offline only. Run with Node 24+ and optionally pass an assumed RPM and utterances/minute.
import { translationRetries } from "../server/src/translation-retry.ts";

const rpm = Number(process.argv[2] ?? 60);
const perMinute = Number(process.argv[3] ?? 10);
if (![rpm, perMinute].every((n) => Number.isSafeInteger(n) && n > 0)) {
  throw new Error("Use positive integer values for RPM and utterances/minute.");
}

const busyMs = 100; // Hypothesis
const successMs = 534; // Median of 20 translation requests in english-015.json
const minute = 60_000;
type ResponsePolicy = (sent: number, at: number) => "ok" | "busy" | string;

async function simulate(targets: number, starts: number[], respond: ResponsePolicy) {
  let now = 0;
  let sent = 0;
  let missing = 0;
  let partial = 0;
  let empty = 0;
  const durations: number[] = [];
  const jobs: { time: number, done: () => void }[] = [];
  const wait = (ms: number) => new Promise<void>((done) => jobs.push({ time: now + ms, done }));
  async function send() {
    const reply = respond(++sent, now);
    await wait(reply === "ok" ? successMs : busyMs);
    return new Response(null, {
      status: reply === "ok" ? 200 : 429,
      headers: reply === "ok" || reply === "busy" ? {} : { "Retry-After": reply },
    });
  }
  async function utterance(start: number) {
    await wait(start);
    const retries = translationRetries(3000, now, () => now);
    const results = await Promise.all(Array.from({ length: targets }, () => retries.request(send, wait)));
    const lost = results.filter((r) => !r?.ok).length;
    missing += lost;
    if (lost === targets) empty++;
    else if (lost) partial++;
    // v2 returns all available translations together, including an empty set when all fail.
    durations.push(now - start);
  }
  const flow = Promise.all(starts.map(utterance));
  // Finish continuations at the current time before advancing the virtual clock.
  while (jobs.length) {
    jobs.sort((a, b) => a.time - b.time);
    const time = jobs[0].time;
    now = time;
    while (jobs[0]?.time === time) jobs.shift()?.done();
    await new Promise<void>((resolve) => setImmediate(resolve));
  }
  await flow;
  durations.sort((a, b) => a - b);
  return {
    sent, missing, partial, empty,
    p95Ms: durations[Math.ceil(durations.length * 0.95) - 1],
  };
}

// A hypothetical shared sliding window. Only accepted calls consume a slot.
// Includes replies to late retries at the boundary of the sample minute.
function slidingWindow(limit: number): ResponsePolicy {
  const accepted: number[] = [];
  return (_, now) => {
    while (accepted.length && accepted[0] <= now - minute) accepted.shift();
    if (accepted.length >= limit) return "busy";
    accepted.push(now);
    return "ok";
  };
}

console.log(`Scenario only. Assumed ${rpm} RPM, ${perMinute} utterances per minute per stream. No load sent.`);
console.log("Targets | max streams by mean demand | calls/min for 1, 3, 6, 12 streams");
for (let languages = 1; languages <= 4; languages++) {
  const demand = languages * perMinute;
  const table = [1, 3, 6, 12].map((n) => demand * n);
  console.log(languages, "|", Math.floor(rpm / demand), "|", table.join(", "));
}
console.log("Per utterance (four targets), before any draft translation fallback");
for (const [name, failures, retryAfter] of [
  ["Normal", 0, "busy"],
  ["One transient 429", 1, "busy"],
  ["All four initially busy", 4, "busy"],
  ["Sustained 429", Infinity, "busy"],
  ["Sustained 429, Retry-After 60s", Infinity, "60"],
] as const) console.log(name, await simulate(4, [0], (n) => n <= failures ? retryAfter : "ok"));

console.log("One minute, equally spaced utterances across streams, one key, no Retry-After");
console.log("Streams | targets | demand | sent | missing translations | partial groups | empty groups | p95 ms");
for (const streams of [1, 3, 6, 12]) {
  const count = streams * perMinute;
  const starts = Array.from({ length: count }, (_, i) => Math.floor(minute * i / count));
  for (const targets of [1, 2, 4]) {
    const r = await simulate(targets, starts, slidingWindow(rpm));
    console.log([streams, targets, count * targets, r.sent, r.missing, r.partial, r.empty, r.p95Ms].join(" | "));
  }
}
