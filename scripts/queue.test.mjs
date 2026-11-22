import assert from "node:assert/strict";
import test from "node:test";
import { changePhase, isPlaylistLink, nextJob, parseBatch, reservesUrl, retryJob } from "../src/queue.ts";

const job = (id, phase = "Queued", url = "https://fixture.example/" + id) => ({
  id, phase, url, mode: "best", height: null, destination: "C:/Downloads",
});

test("dispatches the first pending job only when resumed and idle", () => {
  const jobs = [job("a", "Cancelled"), job("b"), job("c")];
  assert.equal(nextJob(jobs, false, false), undefined);
  assert.equal(nextJob(jobs, true, true), undefined);
  assert.equal(nextJob(jobs, true, false).id, "b");
  jobs[1] = changePhase(jobs[1], "Cancelled");
  assert.equal(nextJob(jobs, true, false).id, "c");
});

test("enforces job state transitions through analysis, processing and verification", () => {
  let item = job("a");
  assert.equal(changePhase(item, "Completed"), item);
  for (const phase of ["Analyzing", "Downloading", "Processing", "Completed"]) {
    item = changePhase(item, phase);
    assert.equal(item.phase, phase);
  }
  assert.equal(changePhase(item, "Failed"), item);
});

test("marks active and queued cancellations and retries at the tail", () => {
  const a = changePhase(changePhase(job("a"), "Analyzing"), "Cancelled", { error: "previous attempt" });
  assert.equal(a.phase, "Cancelled");
  const retried = retryJob([a, job("b")], "a");
  assert.deepEqual(retried.map(item => item.id), ["b", "a"]);
  assert.equal(retried[1].phase, "Queued");
  assert.equal(retried[1].error, undefined);
  assert.equal(reservesUrl(a), false);
  const duplicate = [a, job("new", "Queued", a.url)];
  assert.equal(retryJob(duplicate, "a"), duplicate);
  assert.equal(retryJob([job("a", "Completed")], "a")[0].phase, "Completed");
});

test("validates HTTPS batch links and removes canonical duplicates", () => {
  const result = parseBatch([
    "https://FIXTURE.example:443/1#source",
    "https://fixture.example/1",
    "https://fixture.example/2?item=2",
    "http://fixture.example/3",
    "https://account:secret@fixture.example/3",
    "https://fixture.example:8080/3",
    "https://fixture.example/a bad",
    "file:///tmp/3",
  ].join("\r\n"), ["https://fixture.example/2?item=2"]);
  assert.deepEqual(result, { accepted: ["https://fixture.example/1"], invalid: 5, duplicates: 2, overflow: 0 });
});

test("caps the queue even for repeated and oversized input", () => {
  assert.deepEqual(parseBatch("https://one.example/\nhttps://two.example/\nhttps://two.example/#!", [], 1),
    { accepted: ["https://one.example/"], invalid: 0, duplicates: 1, overflow: 1 });
  assert.equal(parseBatch("https://example.test/" + "x".repeat(8192), []).invalid, 1);
});

test("keeps restored interrupted work paused until a manual retry", () => {
  const interrupted = { ...job("a", "Interrupted"), error: "Interrupted", height: 720, title: "Saved title" };
  assert.equal(nextJob([interrupted], true, false), undefined);
  const restored = retryJob([interrupted, job("b")], "a");
  assert.equal(nextJob(restored, false, false), undefined);
  assert.deepEqual(restored.map(item => item.id), ["b", "a"]);
  assert.equal(restored[1].height, 720);
  assert.equal(restored[1].title, "Saved title");
});

test("routes explicit YouTube playlists to preview and leaves single videos alone", () => {
  assert.equal(isPlaylistLink("https://www.youtube.com/playlist?list=test"), true);
  assert.equal(isPlaylistLink("https://www.youtube.com/watch?v=abc&list=test"), false);
  assert.equal(isPlaylistLink("https://www.youtube.com.example/playlist?list=test"), false);
  assert.equal(isPlaylistLink("https://a:b@youtube.com/playlist?list=test"), false);
});