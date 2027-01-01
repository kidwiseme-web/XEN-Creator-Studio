import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { copyFile, readFile, rename, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { announceDialog } from "./studio-qa.mjs";

export async function sequenceQa(ctx) {
  const { root, project, evaluate, button, call, waitFor, current, launch, replace, updateInput } = ctx;
  const fixture = join(project, ".toolchain", "mission-018", "candidate", "mission-016-qa-1795451911256");
  const audio = join(root, "A Audio.mkv");
  const silent = join(root, "B Silent.mkv");
  const hidden = join(root, "B unavailable.mkv");
  const slow = join(root, "C Long playback.mp4");
  const saved = join(root, "Sequence.xenproj");
  const sequenceExport = process.env.XEN_TEST_MISSION020_MODE === "Sequence";
  const verified = join(root, "Verified sequence.mp4");
  const aborted = join(root, "Cancelled sequence.mp4");
  const go = async () => {
    await waitFor("Boolean(document.querySelector('[data-workspace=Studio]'))");
    await evaluate("document.querySelector('[data-workspace=Studio]').click()");
    await waitFor("document.querySelector('[data-workspace=Studio]')?.getAttribute('aria-current') === 'page'");
  };
  const press = name => evaluate(button(name) + ".click()");
  const view = () => call("studio_snapshot");
  const ready = "!document.querySelector('.studio-operation')";
  const wait = expression => waitFor(expression, 120_000, true);
  const preview = "document.querySelector('.studio-preview video')?.readyState >= 1";
  const copy = path => readFile(path).then(bytes => createHash("sha256").update(bytes).digest("hex"));
  const select = index => evaluate("document.querySelectorAll('.studio-clip-select')[" + index + "].click()");
  const pick = async (name, title, path, expected) => {
    await press(name);
    await announceDialog(ctx, title, path);
    await waitFor(ready + (expected ? " && (" + expected + ")" : ""), 240_000, true);
  };

  await copyFile(join(fixture, "Audio.mkv"), audio);
  await copyFile(join(fixture, "Silent.mkv"), silent);
  await copyFile(join(project, ".toolchain", "mission-010-fixtures", "Long playback.mp4"), slow);
  const hashes = await Promise.all([audio, silent, slow].map(copy));
  await go();
  await wait(button("Import multiple videos") + "?.disabled === false");
  assert.match((await view()).workerDiagnostic, /AppContainer enabled/);
  await current().screenshot(join(root, "01-multiple-import.png"));
  await pick("Import multiple videos", "Add video clips", '"' + audio + '" "' + silent + '"',
    "document.querySelectorAll('.studio-clip-select').length === 2");
  const two = await view();
  assert.deepEqual(two.clips.map(clip => clip.name).sort(), ["A Audio.mkv", "B Silent.mkv"]);
  assert.ok(two.clips.every(clip => clip.linked));
  assert.notEqual(two.clips[0].durationUs, two.clips[1].durationUs);
  assert.equal(two.sequenceDurationUs, two.clips.reduce((sum, clip) => sum + clip.trimmedDurationUs, 0));

  const audioIndex = two.clips.findIndex(clip => clip.name === "A Audio.mkv");
  const originalAudio = two.clips[audioIndex];
  await select(audioIndex);
  await wait("document.querySelector('.studio-source')?.textContent === 'A Audio.mkv' && " + preview);
  await press("Play");
  await wait("document.querySelector('video')?.currentTime > 0.12");
  await press("Pause");
  await updateInput("#trim-start", "0.500", "HTMLInputElement", "input");
  await updateInput("#trim-end", "2.500", "HTMLInputElement", "input");
  await press("Apply trim");
  await wait("document.querySelector('#trim-start')?.value.includes('0.5') && " + button("Apply trim") + ".disabled");
  const edited = (await view()).clips.find(clip => clip.id === originalAudio.id);
  assert.ok(edited.trimmedDurationUs < originalAudio.trimmedDurationUs);

  await pick("Add video clips", "Add video clips", audio, "document.querySelectorAll('.studio-clip-select').length === 3");
  const three = await view();
  assert.deepEqual(three.clips.map(clip => clip.name), [...two.clips.map(clip => clip.name), "A Audio.mkv"]);
  assert.equal(three.clips[2].trimmedDurationUs, originalAudio.durationUs);
  assert.notEqual(three.clips[2].id, originalAudio.id);
  if (sequenceExport) {
    assert.equal(await evaluate("document.querySelector('[data-export]').disabled"), false);
  } else {
    assert.equal(await evaluate("document.querySelector('[data-export]').disabled"), true);
  }

  await evaluate("document.querySelector('[aria-label=\"Move clip 3 earlier\"]').focus()");
  await current().key("Enter");
  await wait("document.querySelector('.studio-notice')?.textContent === 'Clip moved to position 2.'");
  const reordered = await view();
  assert.deepEqual(reordered.clips.map(clip => clip.id), [three.clips[0].id, three.clips[2].id, three.clips[1].id]);
  assert.equal(reordered.selectedClipId, three.clips[2].id);
  assert.equal(await evaluate("document.activeElement.getAttribute('aria-label')"), "Move clip 2 earlier");
  await evaluate("document.querySelector('.studio-sequence').scrollIntoView()");
  const ax = await current().accessibility();
  assert.ok(ax.some(node => node.name?.value === "Move clip 2 earlier" && node.role?.value === "button"));
  await current().screenshot(join(root, "02-reordered-sequence.png"));

  await pick("Save project", "Save XEN project", saved, "document.querySelector('.studio-notice')?.textContent === 'Project saved.'");
  const model = JSON.parse(await readFile(saved, "utf8"));
  const savedHash = await copy(saved);
  assert.equal(model.schemaVersion, 3);
  assert.deepEqual(model.clips.map(clip => clip.id), reordered.clips.map(clip => clip.id));
  assert.ok(!JSON.stringify(model).includes(root));

  await press("Add video clips");
  await announceDialog(ctx, "Add video clips", slow);
  await waitFor("document.querySelector('.studio-operation strong')?.textContent === 'Importing video'", 30_000, true);
  console.log("After confirming the long video, cancel the active import with the fixture UI.");
  await waitFor("document.querySelector('.studio-notice')?.textContent === 'Studio operation cancelled.'", 240_000, true);
  assert.deepEqual((await view()).clips, reordered.clips);

  await evaluate("document.querySelector('[aria-label=\"Remove clip 2 from sequence\"]').click()");
  await wait("document.querySelectorAll('.studio-clip-select').length === 2");
  assert.deepEqual((await view()).clips.map(clip => clip.id), [three.clips[0].id, three.clips[1].id]);
  await wait("document.activeElement.id === 'studio-sequence-heading'");
  assert.equal(await copy(audio), hashes[0]);
  const old = current().child;
  const exited = new Promise(resolve => old.once("exit", resolve));
  assert.ok(old.kill(), "Could not stop the isolated candidate to test restart.");
  await exited;
  assert.equal(await copy(saved), savedHash);

  await rename(silent, hidden);
  replace(await launch());
  await go();
  await pick("Open project", "Open XEN project", saved, "document.querySelectorAll('.studio-clip-select').length === 3");
  const reopened = await view();
  assert.deepEqual(reopened.clips.map(clip => clip.id), model.clips.map(clip => clip.id));
  assert.ok(reopened.clips.every(clip => !clip.linked && clip.durationUs > 0));
  assert.equal(reopened.previewUrl, null);
  if (sequenceExport) {
    assert.equal(await evaluate("document.querySelector('[data-export]').disabled"), true);
    await assert.rejects(evaluate(`window.__TAURI_INTERNALS__.invoke('studio_export', {
      operationId: 995, progress: '__CHANNEL__:' + window.__TAURI_INTERNALS__.transformCallback(() => {})
    }).then(() => { throw Error('Expected export rejection'); }, error => { throw Error(error); })`), /Locate .* before exporting/i);
  }
  assert.equal(reopened.dirty, false);
  const missing = reopened.clips.findIndex(clip => clip.name === "B Silent.mkv");
  await select(missing);
  await wait("document.querySelector('.studio-source')?.textContent === 'B Silent.mkv' && " + button("Locate source video") + "?.disabled === false");
  await pick("Locate source video", "Locate source video", audio, "document.querySelector('.studio-page [role=alert]')?.textContent.includes('differs')");
  assert.equal((await view()).clips[missing].linked, false);
  await current().screenshot(join(root, "03-missing-source.png"));
  await rename(hidden, silent);
  await pick("Locate source video", "Locate source video", silent, preview);
  assert.equal((await view()).clips[missing].linked, true);
  await select(reopened.clips.findIndex(clip => clip.name === "A Audio.mkv"));
  await wait("document.querySelector('.studio-source')?.textContent === 'A Audio.mkv'");
  await pick("Locate source video", "Locate source video", audio, preview);
  const linked = await view();
  assert.ok(linked.clips.every(clip => clip.linked));
  assert.equal(linked.sequenceDurationUs, reordered.sequenceDurationUs);
  assert.equal(await copy(saved), savedHash);
  assert.deepEqual(await Promise.all([audio, silent, slow].map(copy)), hashes);
  let rendered;
  if (sequenceExport) {
    await pick("Export MP4", "Export verified MP4", verified, "document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')");
    rendered = inspectOutput(exe, verified);
    const expectedFrames = linked.clips.reduce((sum, clip) => sum + Math.max(1, Math.round(clip.trimmedDurationUs * 30 / 1e6)), 0);
    assert.equal(Number(rendered.streams.find(stream => stream.codec_name === "h264").nb_read_frames), expectedFrames);
    assert.ok(rendered.streams.some(stream => stream.codec_name === "aac"));
    assert.ok(Math.abs(Number(rendered.format.duration) - expectedFrames / 30) < 0.04);
    await current().screenshot(join(root, "04-verified-sequence.png"));
    await press("Export MP4");
    await announceDialog(ctx, "Export verified MP4", aborted);
    console.log("After confirming the destination, cancel the active sequence export.");
    await waitFor("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.'", 240_000, true);
    await assert.rejects(readFile(aborted), { code: "ENOENT" });
    assert.deepEqual(await Promise.all([audio, silent, slow].map(copy)), hashes);
  }
  await writeFile(join(root, "sequence-results.json"), JSON.stringify({
    two, edited, three, reordered, model, reopened, linked, hashes, savedHash,
    cancel: "active import cancelled without changing clip order",
    recovery: "forced exit with unsaved removal preserved previous commit",
    export: sequenceExport ? { media: rendered, cancelledOutputAbsent: true, relinkGate: true } : "disabled in UI",
  }, null, 2));
  console.log("Sequence passed native multi-select, trim, duplicate, keyboard reorder, save, cancel, removal, restart and scoped relink.");
}

export async function legacyProjectQa(ctx) {
  const { root, project, exe, evaluate, button, call, waitFor, current } = ctx;
  const folder = join(project, ".toolchain", "mission-018", "candidate", "mission-016-qa-1795451911256");
  const original = join(folder, "Composition.xenproj");
  const copied = join(root, "Legacy composition.xenproj");
  const saved = join(root, "Legacy Save As.xenproj");
  const exported = join(root, "Verified legacy composition.mp4");
  const deadline = 240_000;
  const wait = expression => waitFor(expression, deadline, true);
  const view = () => call("studio_snapshot");
  const pick = async (name, title, path, expected) => {
    await evaluate(button(name) + ".click()");
    await announceDialog(ctx, title, path);
    await wait("!document.querySelector('.studio-operation') && (" + expected + ")");
  };
  await copyFile(original, copied);
  const bytes = await readFile(copied);
  const legacy = JSON.parse(bytes);
  assert.equal(legacy.schemaVersion, 2);
  await wait("Boolean(document.querySelector('[data-workspace=Studio]'))");
  await evaluate("document.querySelector('[data-workspace=Studio]').click()");
  await wait("document.querySelector('[data-workspace=Studio]')?.getAttribute('aria-current') === 'page'");
  await pick("Open project", "Open XEN project", copied, "document.querySelectorAll('.studio-clip-select').length === 1");
  const open = await view();
  assert.deepEqual(open.trim, legacy.trim);
  assert.equal(open.clips[0].linked, false);
  for (const slot of ["intro", "outro"]) {
    assert.equal(open[slot].durationMs, legacy[slot].durationMs);
    assert.equal(open[slot].mode, legacy[slot].mode);
    assert.equal(open[slot].imageUrl, null);
  }
  await pick("Locate source video", "Locate source video", join(folder, legacy.sourceName),
    "document.querySelector('.studio-preview video')?.readyState >= 1");
  for (const slot of ["intro", "outro"]) {
    const label = slot[0].toUpperCase() + slot.slice(1);
    await pick("Locate " + slot + " image", "Locate " + label + " image", join(folder, legacy[slot].name),
      button("Replace " + slot + " image") + "?.disabled === false");
  }
  await pick("Save As", "Save XEN project", saved, "document.querySelector('.studio-notice')?.textContent === 'Project saved.'");
  assert.deepEqual(JSON.parse(await readFile(saved)), legacy);
  assert.deepEqual(await readFile(copied), bytes);
  assert.deepEqual(await readFile(original), bytes);
  await pick("Export MP4", "Export verified MP4", exported,
    "document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')");
  const tools = join(dirname(exe), "tools");
  const probe = spawnSync(join(tools, "ffprobe.exe"), [
    "-v", "error", "-count_frames", "-show_entries",
    "stream=codec_type,codec_name,nb_read_frames:format=duration,size", "-of", "json", exported,
  ], { encoding: "utf8", windowsHide: true, timeout: 40_000 });
  assert.equal(probe.status, 0, probe.stderr);
  const media = JSON.parse(probe.stdout);
  assert.ok(media.streams.some(stream => stream.codec_name === "h264" && Number(stream.nb_read_frames) > 0));
  assert.ok(media.streams.some(stream => stream.codec_name === "aac" && Number(stream.nb_read_frames) > 0));
  const seconds = (legacy.trim.endUs - legacy.trim.startUs) / 1e6 + (legacy.intro.durationMs + legacy.outro.durationMs) / 1000;
  assert.ok(Math.abs(Number(media.format.duration) - seconds) < 0.075);
  const decode = spawnSync(join(tools, "ffmpeg.exe"), ["-v", "error", "-xerror", "-i", exported, "-f", "null", "-"],
    { encoding: "utf8", windowsHide: true, timeout: 40_000 });
  assert.equal(decode.status, 0, decode.stderr);
  await current().screenshot(join(root, "legacy-export-complete.png"));
  await writeFile(join(root, "legacy-results.json"), JSON.stringify({ open, legacy, media }, null, 2));
  console.log("Frozen candidate reopened and reattached a schema 2 composition, preserved all metadata in Save As, and fully decoded its export.");
  const sequence = process.env.XEN_TEST_MISSION020_SAVED_SEQUENCE;
  if (sequence) {
    await pick("Open project", "Open XEN project", sequence,
      "document.querySelectorAll('.studio-clip-select').length === 3");
    const detached = await view();
    assert.ok(detached.clips.every(clip => !clip.linked));
    assert.equal(detached.previewUrl, null);
    assert.equal(await evaluate("document.querySelector('[data-export]').disabled"), true);
    await assert.rejects(evaluate(`window.__TAURI_INTERNALS__.invoke('studio_export', {
      operationId: 995, progress: '__CHANNEL__:' + window.__TAURI_INTERNALS__.transformCallback(() => {})
    }).then(() => { throw Error('Expected export rejection'); }, error => { throw Error(error); })`), /Locate .* before exporting/i);
    await pick("Locate source video", "Locate source video", join(dirname(sequence), "B Blue.mkv"),
      "document.querySelector('.studio-page [role=alert]')?.textContent.includes('differs')");
    assert.equal((await view()).previewUrl, null);
    assert.equal(await evaluate("document.querySelector('[data-export]').disabled"), true);
    await current().screenshot(join(root, "sequence-relink-error.png"));
    console.log("Frozen export rejected detached sources before destination selection and kept export disabled after the wrong relink.");
  }
}

function inspectOutput(exe, path) {
  const tools = join(dirname(exe), "tools");
  const probe = spawnSync(join(tools, "ffprobe.exe"), [
    "-v", "error", "-count_frames", "-show_entries",
    "stream=codec_type,codec_name,nb_read_frames:format=duration,size", "-of", "json", path,
  ], { encoding: "utf8", windowsHide: true, timeout: 90_000 });
  assert.equal(probe.status, 0, probe.stderr);
  const decode = spawnSync(join(tools, "ffmpeg.exe"), ["-v", "error", "-xerror", "-i", path, "-f", "null", "-"],
    { encoding: "utf8", windowsHide: true, timeout: 90_000 });
  assert.equal(decode.status, 0, decode.stderr);
  return JSON.parse(probe.stdout);
}

export async function sequenceExportQa(ctx) {
  const {root, exe, evaluate, button, call, waitFor, current, updateInput} = ctx;
  const files = ["A Red.mkv", "B Blue.mkv"].map(name => join(root, name));
  const render = join(root, "Ordered sequence.mp4");
  const cancelled = join(root, "Cancelled sequence.mp4");
  const saved = join(root, "Ordered project.xenproj");
  const ffmpeg = join(dirname(exe), "tools", "ffmpeg.exe");
  const ff = (args, binary = false) => {
    const result = spawnSync(ffmpeg, ["-v", "error", "-nostdin", ...args],
      {encoding: binary ? null : "utf8", windowsHide: true, timeout: 60_000, maxBuffer: 16 * 1024 ** 2});
    assert.equal(result.status, 0, result.error?.message || result.stderr?.toString());
    return result.stdout;
  };
  ff(["-f", "lavfi", "-i", "color=red:s=320x180:r=24:d=8", "-f", "lavfi", "-i",
    "sine=frequency=440:sample_rate=44100:duration=8", "-c:v", "ffv1", "-threads:v", "1", "-c:a", "pcm_s16le", files[0]]);
  ff(["-f", "lavfi", "-i", "color=blue:s=160x120:r=25:d=26", "-c:v", "ffv1", "-threads:v", "1", files[1]]);
  const digest = file => readFile(file).then(bytes => createHash("sha256").update(bytes).digest("hex"));
  const before = await Promise.all(files.map(digest));
  const press = label => evaluate(button(label) + ".click()");
  const wait = expression => waitFor(expression, 240_000, true);
  const view = () => call("studio_snapshot");
  const pick = async (label, title, path, settled) => {
    await wait(button(label) + "?.disabled === false");
    await press(label);
    await announceDialog(ctx, title, path);
    await wait("!document.querySelector('.studio-operation') && (" + settled + ")");
  };
  await wait("Boolean(document.querySelector('[data-workspace=Studio]'))");
  await evaluate("document.querySelector('[data-workspace=Studio]').click()");
  await pick("Import multiple videos", "Add video clips", files.map(file => '"' + file + '"').join(" "),
    "document.querySelectorAll('.studio-clip-select').length === 2");
  const redIndex = (await view()).clips.findIndex(clip => clip.name === "A Red.mkv");
  await evaluate("document.querySelectorAll('.studio-clip-select')[" + redIndex + "].click()");
  await wait("document.querySelector('.studio-source')?.textContent === 'A Red.mkv' && " + button("Play") + "?.disabled === false");
  await evaluate(button("Play") + ".focus()");
  await current().key("Enter");
  await wait("document.querySelector('video')?.currentTime > 0.12");
  await press("Pause");
  await updateInput("#trim-start", "0.5", "HTMLInputElement", "input");
  await updateInput("#trim-end", "2.5", "HTMLInputElement", "input");
  await press("Apply trim");
  await wait(button("Apply trim") + "?.disabled === true");
  assert.equal((await view()).trim.endUs - (await view()).trim.startUs, 2_000_000);
  await pick("Add video clips", "Add video clips", files[0], "document.querySelectorAll('.studio-clip-select').length === 3");
  if ((await view()).clips[0].name === "B Blue.mkv") {
    await evaluate("document.querySelector('[aria-label=\"Move clip 2 earlier\"]').focus()");
    await current().key("Enter");
    await wait("document.querySelector('.studio-notice')?.textContent === 'Clip moved to position 1.'");
  }
  await evaluate("document.querySelector('[aria-label=\"Move clip 3 earlier\"]').focus()");
  await current().key("Enter");
  await wait("document.querySelector('.studio-notice')?.textContent === 'Clip moved to position 2.'");
  await evaluate("document.querySelector('[aria-label=\"Move clip 2 later\"]').focus()");
  await current().key("Enter");
  await wait("document.querySelector('.studio-notice')?.textContent === 'Clip moved to position 3.'");
  const ordered = await view();
  assert.deepEqual(ordered.clips.map(clip => clip.name), ["A Red.mkv", "B Blue.mkv", "A Red.mkv"]);
  assert.deepEqual(ordered.clips.map(clip => clip.trimmedDurationUs), [2_000_000, 26_000_000, 8_000_000]);
  await current().screenshot(join(root, "studio-sequence-dark.png"));
  await pick("Save project", "Save XEN project", saved, "document.querySelector('.studio-notice')?.textContent === 'Project saved.'");
  const projectHash = await digest(saved);
  await pick("Export MP4", "Export verified MP4", render, "document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')");
  const media = inspectOutput(exe, render);
  assert.equal(Number(media.format.duration), 36);
  assert.equal(Number(media.streams.find(track => track.codec_name === "h264").nb_read_frames), 1080);
  assert.ok(media.streams.some(track => track.codec_name === "aac"));
  const pixels = ff(["-i", render, "-vf", "crop=2:2:158:88,scale=1:1,format=rgb24", "-fps_mode", "passthrough", "-f", "rawvideo", "-"], true);
  assert.equal(pixels.length, 1080 * 3);
  for (let index = 0; index < 1080; index++) {
    const rgb = pixels.subarray(index * 3, index * 3 + 3);
    const blue = index >= 60 && index < 840;
    assert.ok(blue ? rgb[2] > 220 && rgb[0] < 32 : rgb[0] > 220 && rgb[2] < 32, "Clip order at frame " + index);
  }
  const audio = ff(["-i", render, "-vn", "-ac", "1", "-f", "s16le", "-"], true);
  for (const [start, expectedSound] of [[1, true], [5, false], [29, true]]) {
    const samples = audio.subarray(start * 96_000, (start + 1) * 96_000);
    let total = 0;
    for (let i = 0; i < samples.length; i += 2) total += Math.abs(samples.readInt16LE(i));
    assert.equal(total / (samples.length / 2) > 300, expectedSound);
  }
  await current().screenshot(join(root, "studio-sequence-export.png"));
  await press("Export MP4");
  await announceDialog(ctx, "Export verified MP4", cancelled);
  await wait("['Rendering','Verifying'].includes(document.querySelector('.studio-operation strong')?.textContent)");
  await press("Cancel operation");
  await wait("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.'");
  await assert.rejects(readFile(cancelled), {code: "ENOENT"});
  assert.deepEqual(await Promise.all(files.map(digest)), before);
  assert.equal(await digest(saved), projectHash);
  await writeFile(join(root, "sequence-export-results.json"),
    JSON.stringify({ordered, media, sourceHashes: before, projectHash, cancelledOutputAbsent: true}, null, 2));
  console.log("Exact sequence verified all 1080 ordered frames, mixed audio, full decode, cancellation and unchanged sources.");
}
