import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmod, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { profiler } from "./mission-006-qa.mjs";

export async function announceDialog(ctx, title, file, overwrite = false, accelerator) {
  const marker = String(Date.now());
  await writeFile(join(ctx.root, "picker-request.json"), JSON.stringify({ title, file, overwrite, accelerator, marker }, null, 2));
  console.log("Waiting for native picker " + title + " / " + marker);
  return marker;
}

export async function selectedDialog(ctx, title, file, overwrite = false, accelerator) {
  const marker = await announceDialog(ctx, title, file, overwrite, accelerator);
  const deadline = Date.now() + 600000;
  let occupied = false;
  while (Date.now() < deadline) {
    const busy = await ctx.evaluate("Boolean(document.querySelector('.studio-operation'))");
    if (!busy && occupied) return;
    if (busy) occupied = true;
    if ((await readFile(join(ctx.root, "picker-confirmed.txt"), "utf8").catch(() => "")).trim() === marker) return;
    await delay(350);
  }
  throw Error("Native picker interaction timed out for " + title);
}
function ff(ctx, tool, args) {
  const result = spawnSync(join(dirname(ctx.exe), "tools", tool + ".exe"), args,
    { encoding: null, windowsHide: true, timeout: 40_000, maxBuffer: 4 * 1024 ** 2 });
  assert.equal(result.status, 0, (result.stderr ?? "").toString());
  return result.stdout;
}
const hash = async file => createHash("sha256").update(await readFile(file)).digest("hex");

function colors(ctx, path) {
  return ff(ctx, "ffmpeg", ["-v", "error", "-i", path, "-map", "0:v:0", "-vf", "crop=2:2,format=gray",
    "-fps_mode", "passthrough", "-f", "rawvideo", "-pix_fmt", "gray", "-"])
    .filter((_, index) => index % 4 === 0);
}

function verify(ctx, path, source, first, end, audio) {
  const probe = JSON.parse(ff(ctx, "ffprobe", ["-v", "error", "-count_frames", "-show_entries",
    "stream=codec_type,codec_name,width,height,nb_read_frames:format=duration,size,format_name", "-of", "json", path]));
  const video = probe.streams.find(stream => stream.codec_type === "video");
  assert.equal(video.codec_name, "h264");
  assert.equal(Number(video.nb_read_frames), end - first);
  assert.equal(probe.streams.find(stream => stream.codec_type === "audio")?.codec_name, audio ? "aac" : undefined);
  assert.ok(Number(probe.format.size) > 0 && probe.format.format_name.includes("mp4"));
  const actual = colors(ctx, path), expected = colors(ctx, source).subarray(first, end);
  assert.equal(actual.length, expected.length);
  for (let index = 0; index < actual.length; index++) {
    assert.ok(Math.abs(actual[index] - expected[index]) <= 3, "Unexpected source frame at output index " + index);
  }
  ff(ctx, "ffmpeg", ["-v", "error", "-xerror", "-i", path, "-f", "null", "-"]);
  return probe;
}

export async function studioQa(ctx) {
  const { root, project, evaluate, button, call, updateInput, current, replace, launch, waitFor, portableEnv } = ctx;
  const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
  const profile = await profiler(project, root, shell);
  const mark = label => profile.mark(label, current().child.pid);
  const press = name => evaluate(button(name) + ".click()");
  const go = name => evaluate("document.querySelector('[data-workspace=" + name + "]').click()");
  const at = name => "document.querySelector('[data-workspace=" + name + "]').getAttribute('aria-current') === 'page'";
  const first = join(root, "Read only 雨 clip.mkv");
  const second = join(root, "Variable rate silent.mkv");
  const invalid = join(root, "Invalid source.mp4");
  const corrupt = join(root, "Damaged project.xenproj");
  const savedFile = join(root, "Clip project 雨.xenproj");
  const copiedFile = join(root, "Clip copy.xenproj");
  const mp4 = join(root, "Exported clip 雨.mp4");
  const vfrMp4 = join(root, "VFR silent result.mp4");
  const cancelOut = join(root, "Cancelled clip.mp4");
  const started = Date.now();
  let downloadHistory;
  const getView = () => call("studio_snapshot");
  const getError = () => evaluate("document.querySelector('.studio-page [role=alert]')?.textContent");
  const keep = "'Keep editing'";
  const active = "document.querySelector('.job[data-phase=Analyzing], .job[data-phase=Downloading], .job[data-phase=Processing]') !== null";
  const fill = (selector, value) => updateInput(selector, value, "HTMLInputElement", "input");
  const elapsed = {};
  const dialogAction = async (name, title, path, overwrite = false, expression) => {
    await evaluate(expression ?? button(name) + ".click()");
    try { await selectedDialog(ctx, title, path, overwrite); }
    catch (error) {
      console.error("Studio dialog state", await getError(), await evaluate("document.querySelector('.studio-operation strong')?.textContent"));
      await current().screenshot(join(root, "dialog-error.png")).catch(() => {});
      throw error;
    }
  };
  const awaitStudio = expression => waitFor(expression, 55000, true);

  try {
    ff(ctx, "ffmpeg", ["-v", "error", "-f", "lavfi", "-i",
      "nullsrc=size=320x180:rate=30:duration=8,geq=lum=16+mod(N*17\\,220):cb=128:cr=128",
      "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=8",
      "-c:v", "ffv1", "-threads:v", "2", "-c:a", "pcm_s16le", first]);
    ff(ctx, "ffmpeg", ["-v", "error", "-f", "lavfi", "-i",
      "nullsrc=size=160x90:rate=30:duration=40,geq=lum=16+mod(N*17\\,220):cb=128:cr=128",
      "-vf", "select=if(lt(t\\,3)\\,not(mod(n\\,2))\\,not(mod(n\\,3))),scale=640:360",
      "-fps_mode", "vfr", "-c:v", "ffv1", "-threads:v", "2", second]);
    await chmod(first, 0o444);
    const hashes = [await hash(first), await hash(second)];
    await writeFile(invalid, "A generated corrupt-media fixture.");
    await writeFile(corrupt, '{"schemaVersion":1,"sourceName":"../outside.mov"}');
    assert.equal(await evaluate(at("Download")), true);

    await go("Home"); await awaitStudio(at("Home"));
    await go("Settings"); await awaitStudio(at("Settings"));
    await go("Help"); await awaitStudio(at("Help"));
    await go("Download");
    await press("Batch links");
    const authorized = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    await updateInput("#batch", authorized + "\n" + ctx.source, "HTMLTextAreaElement", "input");
    await press("Add to queue");
    await waitFor("document.querySelectorAll('.job[data-phase=Queued]').length === 2");
    const originalQueue = (await call("snapshot")).queue.map(job => job.id);
    await mark("concurrent-download-studio");
    await press("Start / resume");
    await waitFor(active);
    await go("Studio");
    await awaitStudio(at("Studio") + " && " + active);
    const importing = Date.now();
    await dialogAction("Import video", "Import video", first);
    await awaitStudio("document.querySelector('.studio-preview video')?.readyState >= 1");
    elapsed.importToPreviewMs = Date.now() - importing;
    const imported = await getView();
    assert.equal(imported.media.filename, "Read only 雨 clip.mkv");
    assert.equal(imported.media.videoCodec, "ffv1");
    assert.equal(imported.media.audioCodec, "pcm_s16le");

    try {
      await press("Play");
      await waitFor("document.querySelector('video').currentTime > 0.3 && !document.querySelector('video').paused", 8000, true);
      await press("Pause");
      await awaitStudio("document.querySelector('video').paused");
    } catch (error) {
      console.error("Playback state", await evaluate("(() => { const v=document.querySelector('video'); return {time:v.currentTime, paused:v.paused, ready:v.readyState, network:v.networkState, error:v.error?.message}; })()"), await getError());
      await current().screenshot(join(root, "playback-error.png")).catch(() => {});
      throw error;
    }
    const names = new Set((await current().accessibility()).filter(node => !node.ignored).map(node => node.name?.value));
    for (const label of ["Trim start", "Trim end", "Playback position", "Preview volume", "Export MP4"]) assert.ok(names.has(label), "Missing accessibility name: " + label);
    await evaluate("document.querySelector('#trim-start').focus()");
    await current().key("Tab");
    assert.equal(await evaluate("document.activeElement.id"), "trim-end");
    assert.equal(await evaluate("document.activeElement.matches(':focus-visible')"), true);
    const seekTimes = [];
    for (const where of [2.4, 5.2, 1.4, 6.4, 0.7]) {
      const begin = Date.now();
      await updateInput(".studio-position input", String(where), "HTMLInputElement", "input");
      await awaitStudio("!document.querySelector('video').seeking && document.querySelector('video').readyState >= 2 && Math.abs(document.querySelector('video').currentTime - " + where + ") < 0.05");
      seekTimes.push(Date.now() - begin);
    }
    elapsed.seekMs = seekTimes;
    await press("Mute");
    await awaitStudio("document.querySelector('video').muted === true");
    await press("Unmute");
    await press("Restart");
    await awaitStudio("document.querySelector('video').currentTime === 0");

    await fill("#trim-start", "1.23"); await fill("#trim-end", "3.77");
    await evaluate("document.querySelector('#trim-end').focus()");
    await current().key("Enter");
    await awaitStudio("document.querySelector('#trim-start')?.value === '00:00:01.233000'");
    let trimmed = (await getView()).trim;
    assert.deepEqual(trimmed, { startUs: 1233000, endUs: 3767000 });
    await evaluate("document.querySelector('#trim-start').focus()");
    await current().key("ArrowUp");
    await awaitStudio("document.querySelector('#trim-start')?.value === '00:00:01.267000'");
    await current().key("ArrowDown");
    await awaitStudio("document.querySelector('#trim-start')?.value === '00:00:01.233000'");
    await press("Play selection");
    await awaitStudio("document.querySelector('video').currentTime > 1.3 && !document.querySelector('video').paused");
    await awaitStudio("document.querySelector('video').paused && document.querySelector('video').currentTime > 3.7");
    await dialogAction("Save project", "Save XEN project", savedFile);
    await awaitStudio("document.querySelector('.shell-context').textContent.includes('Saved')");
    assert.equal(JSON.parse(await readFile(savedFile, "utf8")).sourceName, "Read only 雨 clip.mkv");

    await go("Download");
    await waitFor("document.querySelectorAll('.job').length === 0", 150000);
    downloadHistory = (await call("snapshot")).history;
    assert.ok(originalQueue.every(id => downloadHistory.filter(entry => entry.id === id).length === 1));
    assert.equal((await call("snapshot")).queue.length, 0);
    await go("Studio");
    assert.deepEqual((await getView()).trim, trimmed);
    assert.equal((await getView()).projectName, "Clip project 雨");
    console.log("Cross-workspace download continued, both queued jobs verified once, and the Studio session survived.");

    await mark("studio-export");
    const exporting = Date.now();
    await dialogAction("Export MP4", "Export verified MP4", mp4);
    await awaitStudio("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')");
    elapsed.exportWithDialogMs = Date.now() - exporting;
    const proof = verify(ctx, mp4, first, 37, 113, true);
    await current().screenshot(join(root, "studio-export.png"));

    if (process.env.XEN_TEST_MANUAL_CORE !== "1") {
      await dialogAction("Export MP4", "Export verified MP4", mp4, true);
      await awaitStudio("document.querySelector('.studio-page [role=alert]')?.textContent.includes('already exists')");
      assert.equal((await stat(mp4)).size, Number(proof.format.size));
    }

    await mark("studio-reopen");
    await current().close(true);
    replace(await launch());
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + JSON.stringify(ctx.output));
    assert.deepEqual((await call("snapshot")).history.map(entry => entry.id), downloadHistory.map(entry => entry.id));
    await go("Studio");
    await dialogAction("Open project", "Open XEN project", savedFile);
    await awaitStudio(button("Locate source video") + "?.offsetWidth > 0");
    assert.deepEqual((await getView()).trim, trimmed);
    if (process.env.XEN_TEST_MANUAL_CORE !== "1") {
      await dialogAction("Locate source video", "Locate source video", second);
      await awaitStudio("document.querySelector('.studio-page [role=alert]')?.textContent.includes('differs from the original')");
      assert.equal((await getView()).media, null);
    }
    await dialogAction("Locate source video", "Locate source video", first);
    await awaitStudio("document.querySelector('video')?.readyState >= 1");
    assert.deepEqual((await getView()).trim, trimmed);

    if (process.env.XEN_TEST_MANUAL_CORE === "1") {
      assert.deepEqual([await hash(first), await hash(second)], hashes);
      const report = { elapsed, cfr: proof, hashes, downloadIds: originalQueue, elapsedTotalMs: Date.now() - started };
      await writeFile(join(root, "studio-results.json"), JSON.stringify(report, null, 2));
      console.log("Verified reopened project, playback and exact CFR export. Evidence " + JSON.stringify(report));
      console.log("Mission 008 evidence directory: " + root);
      return;
    }
    await selectedDialog(ctx, "Save XEN project", copiedFile, false, "^+s");
    await awaitStudio("document.querySelector('.shell-context').textContent.includes('Clip copy')");
    assert.deepEqual(JSON.parse(await readFile(copiedFile, "utf8")), JSON.parse(await readFile(savedFile, "utf8")));

    await dialogAction("Open project", "Open XEN project", corrupt);
    await awaitStudio("document.querySelector('.studio-page [role=alert]')?.textContent.includes('damaged')");
    assert.equal((await getView()).projectName, "Clip copy");
    await dialogAction("Replace video", "Import video", invalid);
    await awaitStudio("document.querySelector('.studio-page [role=alert]')?.textContent.includes('selected video')");
    assert.match(await getError(), /Could not read the selected video/);
    assert.deepEqual((await getView()).trim, trimmed);

    await fill("#trim-start", "1.2");
    await press("New project");
    await awaitStudio("document.querySelector('.studio-confirm').open");
    await current().key("Escape");
    await awaitStudio("!document.querySelector('.studio-confirm').open");
    assert.deepEqual((await getView()).trim, trimmed);
    await press("Reset trim");
    await awaitStudio("document.querySelector('#trim-start').value === '00:00:00.000000'");
    await press("New project");
    await awaitStudio("document.querySelector('.studio-confirm').open");
    await press("Discard changes");
    await awaitStudio(button("Import video") + "?.offsetWidth > 0");

    await mark("studio-vfr");
    await dialogAction("Import video", "Import video", second);
    await awaitStudio("document.querySelector('video')?.readyState >= 1");
    assert.equal((await getView()).media.audioCodec, null);
    await fill("#trim-start", "1"); await fill("#trim-end", "4");
    await press("Apply trim");
    await awaitStudio("document.querySelector('#trim-start').value === '00:00:01.000000'");
    await dialogAction("Export MP4", "Export verified MP4", vfrMp4);
    await awaitStudio("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')");
    const vfr = verify(ctx, vfrMp4, second, 15, 55, false);

    await mark("studio-cancel");
    await press("Reset trim");
    await awaitStudio("document.querySelector('#trim-start').value === '00:00:00.000000'");
    await dialogAction("Export MP4", "Export verified MP4", cancelOut);
    await awaitStudio("document.querySelector('.studio-operation strong')?.textContent === 'Rendering'");
    await press("Cancel operation");
    await awaitStudio("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.' && !document.querySelector('.studio-operation') && !document.querySelector('.studio-page [role=alert]')?.textContent");
    assert.ok(!(await readdir(root)).some(name => name.startsWith(".xen-studio-stage-") || name === "Cancelled clip.mp4"));
    assert.deepEqual([await hash(first), await hash(second)], hashes);

    await current().viewport(650, 680);
    assert.equal(await evaluate("document.querySelector('.studio-page').scrollWidth <= document.documentElement.clientWidth"), true);
    await current().screenshot(join(root, "studio-narrow.png"));
    await current().viewport(null);
    const report = { elapsed, cfr: proof, vfr, hashes, downloadIds: originalQueue, elapsedTotalMs: Date.now() - started };
    await writeFile(join(root, "studio-results.json"), JSON.stringify(report, null, 2));
    console.log("Studio evidence " + JSON.stringify(report));
    console.log("Mission 008 evidence directory: " + root);
    await press("New project");
    await awaitStudio("document.querySelector('.studio-confirm').open");
    await press("Discard changes");
    await awaitStudio(button("Import video") + "?.offsetWidth > 0");
  } finally {
    await profile.stop();
  }
}
