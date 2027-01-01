import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { announceDialog } from "./studio-qa.mjs";

const digest = async path => createHash("sha256").update(await readFile(path)).digest("hex");

export async function libraryQa(ctx) {
  const { button, call, evaluate, waitFor } = ctx;
  const click = name => evaluate(button(name) + ".click()");
  const show = () => evaluate("document.querySelector('[data-workspace=\"Media Library\"]').click()");
  const approve = join(ctx.root, "Authorized fixture");
  await mkdir(join(approve, "Nested"), {recursive:true});
  const source = join(approve, "Blue.mp4");
  const copy = join(approve, "Nested", "Copy.mp4");
  const ff = spawnSync(join(dirname(ctx.exe), "tools", "ffmpeg.exe"),
    ["-v", "error", "-f", "lavfi", "-i", "testsrc2=duration=5:size=320x180:rate=30",
      "-c:v", "libx264", "-pix_fmt", "yuv420p", source], {windowsHide:true, timeout:30_000, encoding:"utf8"});
  assert.equal(ff.status, 0, ff.stderr);
  await copyFile(source, copy);
  await writeFile(join(approve, "Ignored.txt"), "synthetic");
  const original = await digest(source);
  await show();
  await waitFor(button("Add folder") + "?.disabled === false");
  await announceDialog(ctx, "Choose a media library folder", approve);
  await click("Add folder");
  await waitFor(button("Rescan Authorized fixture") + "?.textContent", 160_000);
  const fetch = (filters = {}) => call("library_catalog", {search:"", collection:"", favorites:false, offset:0, ...filters});
  assert.deepEqual((await fetch()).rows.map(row => row.name).sort(), ["Blue.mp4", "Copy.mp4"]);
  await evaluate("Array.from(document.querySelectorAll('.library-results button')).find(el => el.textContent.includes('Blue.mp4')).click()");
  const details = {label:"Keeper",tags:"blue, sample",collection:"Test collection",favorite:true};
  await evaluate("(() => {const inputs=document.querySelectorAll('.library-detail form input');const values=" +
    JSON.stringify([details.label, details.tags, details.collection]) +
    ";values.forEach((value,i) => {Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(inputs[i],value);inputs[i].dispatchEvent(new Event('input',{bubbles:true}));});inputs[3].click();})()");
  await click("Save library details");
  await waitFor("document.querySelector('[aria-labelledby=library-heading]')?.textContent.includes('Library details saved.')");
  const matching = await fetch({search:"sample",collection:"Test collection",favorites:true});
  assert.equal(matching.rows.length, 1);
  assert.equal(matching.rows[0].label, "Keeper");
  await click("Find exact copies");
  await waitFor("document.querySelector('.library-detail [role=status]')?.textContent.includes('1 exact matches')");
  await click("Preview");
  await waitFor("document.querySelector('.library-detail video')?.readyState >= 1", 65_000);
  await evaluate("void document.querySelector('.library-detail video').play().catch(() => {})");
  await waitFor("document.querySelector('.library-detail video')?.currentTime > 0.5", 12_000);
  await evaluate("document.querySelector('.library-detail video').pause()");
  await waitFor("document.querySelector('.library-results img')?.naturalWidth > 0");
  await ctx.restart();
  await show();
  await waitFor(button("Rescan Authorized fixture") + "?.textContent");
  const persisted = (await fetch({favorites:true})).rows[0];
  for (const [field, expected] of Object.entries(details)) assert.equal(persisted[field], expected);
  assert.ok(persisted.thumbnail?.startsWith("data:image/jpeg;base64,"));
  await evaluate("Array.from(document.querySelectorAll('.library-results button')).find(el => el.textContent.includes('Keeper')).click()");
  await click("Add to Studio");
  await waitFor("document.querySelector('[data-workspace=Studio]')?.getAttribute('aria-current') === 'page'");
  await waitFor("document.querySelector('.studio-source')?.textContent === 'Blue.mp4'");
  assert.match((await call("studio_snapshot")).workerDiagnostic, /AppContainer enabled/);
  assert.equal(await digest(source), original);
  assert.equal(await digest(copy), original);
  const copyId = (await fetch({search:"Copy.mp4"})).rows[0].id;
  await writeFile(copy, "changed after indexing");
  await assert.rejects(call("library_preview", {id:copyId}), /source changed since indexing/i);
  await show();
  const bulk = join(approve, "Generated inventory");
  await mkdir(bulk);
  let count = 2;
  for (const expected of [100, 1000, 10_000]) {
    for (let start = count; start < expected; start += 100) {
      await Promise.all(Array.from({length:Math.min(100, expected-start)}, (_, index) =>
        writeFile(join(bulk, "asset-" + (start+index) + ".mp4"), "synthetic index fixture")));
    }
    const started = performance.now();
    await click("Rescan Authorized fixture");
    await waitFor("document.querySelector('[aria-labelledby=library-heading] p[role=status]')?.textContent.startsWith(" +
      JSON.stringify(expected + " videos indexed.") + ")", 155_000);
    const scanMs = Math.round(performance.now() - started);
    const searchStart = performance.now();
    const page = await fetch();
    const hit = await fetch({search:"asset-" + (expected-1) + ".mp4"});
    assert.equal(page.rows.length, 80);
    assert.ok(page.more);
    assert.equal(hit.rows.length, 1);
    console.log(expected + " indexed items, " + scanMs + " ms scan including UI observation, " +
      Math.round(performance.now() - searchStart) + " ms for two catalog queries.");
    count = expected;
  }
  assert.equal(await digest(source), original);
  console.log("Media Library QA passed folder consent, recursive indexing, metadata and filters, exact copies, video-only playback, cached thumbnail, normal restart, isolated Studio import, and unchanged source hashes.");
}
