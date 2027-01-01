import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFile, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { profiler } from "./mission-006-qa.mjs";
import { announceDialog, selectedDialog } from "./studio-qa.mjs";

export async function compositionQa(ctx) {
  const { root, exe, project, evaluate, button, call, updateInput, current, replace, launch, waitFor, portableEnv } = ctx;
  const fixtures = join(project, ".toolchain", "mission-009-fixtures");
  const existing = process.env.XEN_TEST_COMPOSITION_REOPEN;
  const mission010 = process.env.XEN_TEST_MISSION010 === "1";
  const mission016 = process.env.XEN_TEST_MISSION016 === "1";
  const mission015 = mission016 || process.env.XEN_TEST_MISSION015 === "1";
  const mission014 = process.env.XEN_TEST_MISSION014 === "1";
  const mission011 = mission014 || process.env.XEN_TEST_MISSION011 === "1" || process.env.XEN_TEST_MISSION012 === "1" || process.env.XEN_TEST_MISSION013 === "1";
  const paths = Object.fromEntries(["Audio.mkv", "Silent.mkv", "Intro.png", "Outro.jpg", "Still.webp"].map(name => [name, join(existing || root, name)]));
  if (!existing) await Promise.all(Object.entries(paths).map(([name, file]) => copyFile(join(fixtures, name), file)));
  const digest = async () => Promise.all(Object.values(paths).map(async file => createHash("sha256").update(await readFile(file)).digest("hex")));
  const before = await digest();
  const activate = async selector => {
    await evaluate(selector + ".focus()");
    await current().key("Enter");
  };
  const press = name => activate("Array.from(document.querySelectorAll('button')).find(b => b.offsetWidth > 0 && b.textContent === " + JSON.stringify(name) + ")");
  const go = async name => {
    await activate("document.querySelector('[data-workspace=" + name + "]')");
    await waitFor("document.activeElement === document.querySelector('#" + name.toLowerCase() + "-heading')", 5000, true);
  };
  const view = () => call("studio_snapshot");
  const pick = async (name, title, path) => {
    await press(name);
    await selectedDialog(ctx, title, path);
  };
  const source = paths["Audio.mkv"];
  const saved = join(root, "Composition.xenproj");
  const copy = join(existing || root, "Composition copy.xenproj");
  const output = join(root, "Composition.mp4");
  const field = (selector, value, prototype = "HTMLInputElement", event = "input") => updateInput(selector, value, prototype, event);
  const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
  const profile = await profiler(project, root, shell);
  const mark = label => profile.mark(label, current().child.pid);
  const ff = (tool, args) => {
    const job = spawnSync(join(dirname(exe), "tools", tool + ".exe"), args, { windowsHide: true, timeout: 60_000 });
    assert.equal(job.status, 0, job.stderr?.toString());
    return job.stdout;
  };
  const results = { startupMs: current().startupMs };
  const visualAudit = process.env.XEN_TEST_CREATOR_VISUALS === "1";
  const creatorCandidate = process.env.XEN_TEST_CREATOR_CANDIDATE === "1";
  async function capture(name) {
    if (visualAudit) await current().screenshot(join(root, name + ".png"));
  }
  async function measureFold(key) {
    if (!visualAudit) return;
    results.fold ??= {};
    results.fold[key] = await evaluate(`(()=>{
      const viewport = window.innerHeight;
      const bounds = selectors => {
        const element = selectors.map(s => document.querySelector(s)).find(e => e?.offsetWidth);
        if (!element) return null;
        const r = element.getBoundingClientRect();
        return { top: Math.round(r.top + scrollY), bottom: Math.round(r.bottom + scrollY) };
      };
      return {
        viewport,
        import: bounds([".studio-empty .primary"]),
        preview: bounds([".studio-preview video"]),
        playback: bounds([".studio-position"]),
        trimEntry: bounds(["#trim-start"]),
        editJump: bounds(["[data-studio-section=trim]"]),
        export: bounds([".studio-actions .primary[data-export]", ".studio-title .primary"]),
      };
    })()`);
  }
  if (process.env.XEN_STUDIO_APPCONTAINER === "1") {
    assert.equal((await view()).workerDiagnostic, "Development AppContainer enabled");
    results.appContainerDiagnostic = true;
  }

  async function verifyExportShutdown(alreadyAttached = false) {
    const long = join(project, ".toolchain", "mission-010-fixtures", "Long playback.mp4");
    const heavyProject = join(root, "Shutdown project.xenproj");
    const unfinished = join(root, "Unfinished export.mp4");
    if (!alreadyAttached) {
      await pick("Replace video", "Import video", long);
      await waitFor("document.querySelector('video')?.readyState >= 2", 90_000);
      await pick("Save project", "Save XEN project", heavyProject);
      await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Project saved')");
    }
    await mark("active-studio-export");
    await press("Export MP4");
    await announceDialog(ctx, "Export verified MP4", unfinished);
    await waitFor("document.querySelector('.studio-operation strong')?.textContent === 'Rendering'", 600_000, true);

    let tool;
    // The isolated lane copies and grants inputs before the first FFmpeg process starts.
    const sampleBy = Date.now() + (process.env.XEN_STUDIO_APPCONTAINER === "1" ? 30_000 : 3_000);
    while (!tool && Date.now() < sampleBy) {
      const raw = await readFile(join(root, "process-tree.ndjson"), "utf8");
      const sample = raw.trim().split("\n").flatMap(line => {
        try { return [JSON.parse(line)]; } catch { return []; }
      }).findLast(row => row.stage === "active-studio-export" && row.processes.some(p => p.name === "ffmpeg"));
      tool = sample?.processes.find(p => p.name === "ffmpeg");
      if (!tool) await delay(100);
    }
    assert.ok(tool, "Expected a real FFmpeg descendant during export");
    process.kill(tool.pid, 0);
    results.activeExportFfmpegPid = tool.pid;
    results.activeExportShutdownMs = await current().close(true, "during Studio export");
    const goneBy = Date.now() + 5000;
    for (;;) {
      try { process.kill(tool.pid, 0); }
      catch (error) { if (error.code === "ESRCH") break; throw error; }
      assert.ok(Date.now() < goneBy, "FFmpeg survived the closing XEN host");
      await delay(50);
    }
    assert.equal(await stat(unfinished).then(() => true, error => {
      if (error.code === "ENOENT") return false;
      throw error;
    }), false);
    assert.ok(!(await readdir(root)).some(name => name.startsWith(".xen-studio-stage-")));
    const restartedAt = performance.now();
    replace(await launch());
    await waitFor("document.querySelector('[data-workspace=Download]')?.getAttribute('aria-current') === 'page'");
    results.restartAfterActiveExportMs = Math.round(performance.now() - restartedAt);
    assert.equal((await view()).recoveryNotice, null);
    console.log("Active Studio export shutdown cancelled FFmpeg and published no result.");
  }

  async function verifyConcurrentRender(cancelStudio = false) {
    await go("Download");
    await press("Batch links");
    await field("#batch", cancelStudio
      ? "https://raw.githubusercontent.com/mdn/learning-area/refs/heads/main/accessibility/multimedia/rabbit320.mp4"
      : ctx.source, "HTMLTextAreaElement");
    await press("Add to queue");
    await waitFor("document.querySelectorAll('.job[data-phase=Queued]').length === 1");
    const queued = (await call("snapshot")).queue.at(-1);
    assert.ok(queued);
    await go("Studio");
    const outputFile = join(root, cancelStudio ? "Concurrent cancelled.mp4" : "Concurrent verified.mp4");
    const stage = cancelStudio ? "cancel-studio-during-download" : "render-and-download";
    await mark(stage);
    await press("Export MP4");
    await announceDialog(ctx, "Export verified MP4", outputFile);
    await waitFor("document.querySelector('.studio-operation strong')?.textContent === 'Rendering'", 600_000, true);
    const tree = join(root, "process-tree.ndjson");
    const workers = (timeline, requireDownload) => timeline.split("\n").flatMap(line => {
      try { return [JSON.parse(line)]; } catch { return []; }
    }).find(row => row.stage === stage &&
      row.processes.some(process => process.name === "ffmpeg" && process.studioWorker) &&
      (!requireDownload || row.processes.some(process => process.name === "yt-dlp")));
    const activeBy = Date.now() + 30_000;
    while (!workers(await readFile(tree, "utf8"), false)) {
      assert.ok(Date.now() < activeBy, "Expected active isolated FFmpeg before starting Download");
      await delay(50);
    }
    await go("Download");
    await press("Start / resume");
    if (cancelStudio) {
      await go("Studio");
      const before = Date.now() + 25_000;
      let overlap;
      while (!(overlap = workers(await readFile(tree, "utf8"), true)) && Date.now() < before) {
        await delay(50);
      }
      assert.ok(overlap, "Expected simultaneous FFmpeg and yt-dlp before Studio cancellation");
      const tool = overlap.processes.find(process => process.name === "ffmpeg" && process.studioWorker);
      const downloader = overlap.processes.find(process => process.name === "yt-dlp");
      process.kill(tool.pid, 0);
      process.kill(downloader.pid, 0);
      await press("Cancel operation");
      await waitFor("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.' && !document.querySelector('.studio-operation') && !document.querySelector('.studio-page [role=alert]')?.textContent", 30_000, true);
      assert.equal(await stat(outputFile).then(() => true, error => {
        if (error.code === "ENOENT") return false;
        throw error;
      }), false);
      assert.throws(() => process.kill(tool.pid, 0), { code: "ESRCH" });
      results.cancelWithDownload = { studioPid: tool.pid, downloaderPid: downloader.pid };
      await go("Download");
    }
    await waitFor("document.querySelectorAll('.job').length === 0", 120_000);
    const row = (await call("snapshot")).history.filter(entry => entry.id === queued.id);
    assert.equal(row.length, 1, "The concurrent download should publish one history record");
    ff("ffmpeg", ["-v", "error", "-xerror", "-i", row[0].path, "-f", "null", "-"]);
    await go("Studio");
    if (!cancelStudio) {
      await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')", 120_000);
      ff("ffmpeg", ["-v", "error", "-xerror", "-i", outputFile, "-f", "null", "-"]);
      const overlap = workers(await readFile(tree, "utf8"), true);
      assert.ok(overlap, "Expected a Windows sample containing both the isolated Studio FFmpeg and downloader");
      results.concurrentWorkerSample = overlap.processes.filter(process => process.studioWorker || process.name === "yt-dlp").map(({name,pid}) => ({name,pid}));
    }
    assert.ok(!(await readdir(root)).some(name => name.startsWith(".xen-studio-stage-")));
    const workerRoot = join(root, "app-data", "studio-worker-v1");
    assert.deepEqual(await readdir(workerRoot), ["owner.lock"]);
    console.log(cancelStudio
      ? "Cancelled active isolated FFmpeg while the live download completed and decoded once."
      : "Isolated render and Download overlapped in a Windows process sample. Both outputs fully decoded.");
  }

  async function manualAccessibility() {
    if (process.env.XEN_TEST_COMPOSITION_A11Y !== "1") return;
    await writeFile(join(root, "accessibility-ready.txt"), "Studio project saved and sources loaded.");
    const until = Date.now() + (mission014 ? 480_000 : 150_000);
    while (Date.now() < until) {
      if (await readFile(join(root, "accessibility-done.txt"), "utf8").catch(() => "")) return;
      await delay(500);
    }
  }

  async function verifyReopen() {
    await go("Studio");
    await pick("Open project", "Open XEN project", copy);
    await waitFor(button("Locate source video") + "?.offsetWidth > 0");
    const reopened = await view();
    assert.deepEqual([reopened.intro.durationMs, reopened.outro.mode, reopened.trim.endUs], [3000, "center", 3500000]);
    assert.equal(reopened.intro.imageUrl, null);
    assert.equal(reopened.outro.imageUrl, null);
    results.reopened = true;
    await capture("11-relink-required");
    await pick("Locate source video", "Locate source video", source);
    await waitFor("document.querySelector('video')?.readyState >= 2");
    await pick("Locate intro image", "Locate intro image", paths["Intro.png"]);
    await waitFor("document.querySelectorAll('.image-card img').length === 1");
    await pick("Locate outro image", "Locate outro image", paths["Outro.jpg"]);
    await waitFor("document.querySelectorAll('.image-card img').length === 2");
    assert.equal((await view()).dirty, false);
    results.relinked = true;
    if (existing && process.env.XEN_TEST_FINAL_SHORTCUT !== "1") await manualAccessibility();
    if (mission010 && process.env.XEN_TEST_STUDIO_ACTIVE_EXPORT === "1") {
      await verifyExportShutdown();
      return;
    }
    if (process.env.XEN_TEST_COMPOSITION_SKIP_LONG === "1") return;
    await waitFor("!document.querySelector('.studio-operation')");
    await evaluate(button("New project") + ".click()");
    await waitFor(button("Import video") + "?.offsetWidth > 0");
    await pick("Import video", "Import video", paths["Silent.mkv"]);
    await waitFor("document.querySelector('video')?.readyState >= 2");
    await exerciseLongPlayback();
  }

  async function exerciseLongPlayback() {
    await mark("long-source-playback");
    const time = Date.now();
    for (let cycle = 0; cycle < 3; cycle++) {
      for (const seekTo of [5, 32, 13, 40]) {
        await field(".studio-position input", String(seekTo));
        await waitFor("!document.querySelector('video').seeking && Math.abs(document.querySelector('video').currentTime - " + seekTo + ") < 0.06", 5000);
      }
      await field(".studio-position input", "4");
      await press("Play");
      await waitFor("document.querySelector('video').currentTime >= 14 && !document.querySelector('video').paused", 14_000);
      await press("Pause");
    }
    results.longVideoPlaybackAndSeekMs = Date.now() - time;
  }

  const traceAccessibility = process.env.XEN_TEST_STUDIO_TRACE === "1";
  async function startAccessibilityTrace() {
    await evaluate(`(${function () {
      const page = document.querySelector(".studio-page");
      const live = page.querySelector("[aria-live=polite]");
      const [recovery, progress] = page.querySelectorAll("[role=status]");
      const alert = page.querySelector("[role=alert]");
      const dialog = page.querySelector("dialog");
      const trace = window.studioAccessibilityTrace = [];
      const label = element => element?.id || (element?.matches("button") ? element.textContent.trim() : element?.tagName);
      const record = (kind, value) => trace.push({
        kind, value, focus: label(document.activeElement),
        time: Math.round(performance.now()),
      });
      const commands = new Set(["studio_import", "studio_save", "studio_export", "studio_cancel", "studio_trim"]);
      const request = window.fetch;
      window.fetch = async function (input, options) {
        const command = typeof input === "string" && input.split("/").at(-1);
        if (!commands.has(command)) return request.apply(this, arguments);
        const body = JSON.parse(options.body);
        const details = { command, operationId: body.operationId, saveAs: body.saveAs };
        record("ipc-request", details);
        const response = await request.apply(this, arguments);
        void response.clone().json().then(result => {
          record("ipc-response", { ...details, status: result?.status, cancelled: result === false, ok: response.ok });
        }, () => record("ipc-response", { ...details, ok: response.ok }));
        return response;
      };
      page.addEventListener("focusin", event => record("focus", label(event.target)));
      page.addEventListener("click", event => {
        const button = event.target.closest("button");
        if (button) record("click", label(button));
      }, true);
      page.addEventListener("keydown", event => {
        if (event.ctrlKey && ["s", "e"].includes(event.key.toLowerCase())) {
          record("shortcut", [event.key, event.shiftKey]);
        }
      }, true);
      new MutationObserver(records => {
        for (const change of records) for (const node of change.addedNodes) {
          if (node.textContent) record("live-addition", node.textContent);
        }
      }).observe(live, { childList: true });
      for (const [kind, node] of [["error", alert], ["progress", progress], ["recovery", recovery]]) {
        new MutationObserver(() => record(kind, node.textContent)).observe(node, {
          childList: true, subtree: true, characterData: true,
        });
      }
      new MutationObserver(() => record("dialog", dialog.open ? dialog.querySelector("h2").textContent : null))
        .observe(dialog, { attributes: true, attributeFilter: ["open"] });
      new MutationObserver(() => {
        const message = page.querySelector(".studio-notice")?.textContent ?? null;
        if (trace.filter(row => row.kind === "visible").at(-1)?.value !== message) record("visible", message);
      }).observe(page, { subtree: true, childList: true, characterData: true });
    }.toString()})()`);
  }

  try {
    if (traceAccessibility) await startAccessibilityTrace();
    if (mission011 && process.env.XEN_TEST_STUDIO_EXTENDED === "1") {
      const long = join(project, ".toolchain", "mission-010-fixtures", "Long playback.mp4");
      const originalDigest = createHash("sha256").update(await readFile(long)).digest("hex");
      const savedProject = join(root, "Shutdown project.xenproj");
      const replay = mission014 && process.env.XEN_TEST_MISSION014_LONG_PROJECT;
      await go("Studio");
      if (replay) {
        await copyFile(replay, savedProject);
        await pick("Open project", "Open XEN project", savedProject);
        await waitFor(button("Locate source video") + "?.offsetWidth > 0");
        await pick("Locate source video", "Locate source video", long);
      } else {
        await pick("Import video", "Import video", long);
      }
      await waitFor("document.querySelector('video')?.readyState >= 2", 90_000);
      await exerciseLongPlayback();
      if (!replay) {
        await pick("Save project", "Save XEN project", savedProject);
        await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Project saved')");
      } else if (mission015) {
        const beforeSave = await readFile(savedProject);
        await press("Save project");
        await waitFor("document.querySelector('.studio-notice')?.textContent === 'Project saved.'");
        assert.deepEqual(await readFile(savedProject), beforeSave);
        results.saveAfterReopen = true;
      }
      if (mission016 && process.env.XEN_TEST_CANCELLATION_A11Y === "1") {
        await manualAccessibility();
      }
      if (mission014) {
        const projectBefore = await readFile(savedProject);
        if (mission016) {
          await evaluate('(' + function () {
            const page = document.querySelector(".studio-page");
            const region = page.querySelector("[aria-relevant=additions]");
            const observed = window.downloadStudioTrace = { requests: [], replies: [], speech: [] };
            const original = window.fetch;
            window.fetch = async function (url, options) {
              const command = String(url).split("/").at(-1);
              if (command === "studio_cancel") {
                observed.requests.push(JSON.parse(options.body).operationId);
              }
              const response = await original.apply(this, arguments);
              if (command === "studio_export") {
                const result = await response.clone().json().catch(() => null);
                if (result?.status === "cancelled") observed.replies.push(JSON.parse(options.body).operationId);
              }
              return response;
            };
            new MutationObserver(records => {
              for (const record of records) for (const node of record.addedNodes) {
                if (node.textContent === "Export cancelled.") observed.speech.push(node.textContent);
              }
            }).observe(region, { childList: true });
          } + ')()');
        }
        await verifyConcurrentRender();
        assert.deepEqual(await readFile(savedProject), projectBefore);
        const cancelled = join(root, "Cancelled export.mp4");
        await press("Export MP4");
        await announceDialog(ctx, "Export verified MP4", cancelled);
        await waitFor("document.querySelector('.studio-operation strong')?.textContent === 'Rendering'", 600_000, true);
        await press("Cancel operation");
        await waitFor("!document.querySelector('.studio-operation')", 20_000, true);
        await waitFor("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.' && !document.querySelector('.studio-operation') && !document.querySelector('.studio-page [role=alert]')?.textContent", 10_000, true);
        assert.equal(await stat(cancelled).then(() => true, error => {
          if (error.code === "ENOENT") return false;
          throw error;
        }), false);
        assert.deepEqual(await readFile(savedProject), projectBefore);
        assert.ok(!(await readdir(root)).some(name => name.startsWith(".xen-studio-stage-")));
        results.cancelAtRenderStart = true;
        console.log("Studio accepted cancellation at render startup and published no file.");
        if (mission015) {
          await verifyConcurrentRender(true);
          assert.deepEqual(await readFile(savedProject), projectBefore);
          if (mission016) {
            await press("Save project");
            await waitFor("document.querySelector('.studio-notice')?.textContent === 'Project saved.'");
            assert.deepEqual(await readFile(savedProject), projectBefore);
            results.savedAfterCancellation = true;
            const trace = await evaluate("window.downloadStudioTrace");
            assert.equal(trace.requests.length, 2);
            assert.equal(new Set(trace.requests).size, 2);
            assert.deepEqual(trace.replies, trace.requests);
            assert.deepEqual(trace.speech, ["Export cancelled.", "Export cancelled."]);
            results.cancellationEvents = trace;
          }
          const retry = join(root, "Export after cancellation.mp4");
          await press("Export MP4");
          await announceDialog(ctx, "Export verified MP4", retry);
          await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')", 120_000);
          ff("ffmpeg", ["-v", "error", "-xerror", "-i", retry, "-f", "null", "-"]);
          assert.deepEqual(await readFile(savedProject), projectBefore);
          results.retryAfterCancel = true;
        }
      }
      await verifyExportShutdown(true);
      assert.equal(createHash("sha256").update(await readFile(long)).digest("hex"), originalDigest);
      return;
    }
    if (existing && process.env.XEN_TEST_ACTIVE_EXPORT_REPLAY === "1") {
      const projectFile = join(existing, "Shutdown project.xenproj");
      const originalProject = await readFile(projectFile);
      await go("Studio");
      await pick("Open project", "Open XEN project", projectFile);
      await waitFor(button("Locate source video") + "?.offsetWidth > 0");
      const long = join(project, ".toolchain", "mission-010-fixtures", "Long playback.mp4");
      const originalDigest = createHash("sha256").update(await readFile(long)).digest("hex");
      await pick("Locate source video", "Locate source video", long);
      await waitFor("document.querySelector('video')?.readyState >= 2", 90_000);
      assert.equal((await view()).dirty, false);
      await verifyExportShutdown(true);
      assert.deepEqual(await readFile(projectFile), originalProject);
      assert.equal(createHash("sha256").update(await readFile(long)).digest("hex"), originalDigest);
      return;
    }
    if (existing) {
      await verifyReopen();
      if (process.env.XEN_TEST_FINAL_SHORTCUT === "1") {
        const shortcutCopy = join(root, "Keyboard copy.xenproj");
        await waitFor("!document.querySelector('.studio-operation')");
        await evaluate("document.querySelector('#trim-start').focus()");
        assert.equal(await evaluate("document.activeElement.id"), "trim-start");
        console.log("Final build: use physical Ctrl+Shift+S from the trim-start field.");
        await selectedDialog(ctx, "Save XEN project", shortcutCopy, false, "Control_L+Shift_L+s");
        const saved = JSON.parse(await readFile(shortcutCopy, "utf8"));
        assert.deepEqual(saved, JSON.parse(await readFile(copy, "utf8")));
        results.finalShortcutFromTrim = true;
        await evaluate("document.querySelector('.studio-position input').focus()");
        assert.equal(await evaluate("document.activeElement.closest('.studio-position') !== null"), true);
        console.log("Final build: use physical Ctrl+Shift+S from the playback slider, then Escape.");
        await selectedDialog(ctx, "Save XEN project", join(root, "Cancelled shortcut.xenproj"), false, "Control_L+Shift_L+s");
        assert.equal((await view()).projectName, "Keyboard copy");
        assert.equal(await stat(join(root, "Cancelled shortcut.xenproj")).then(() => true, error => {
          if (error.code === "ENOENT") return false;
          throw error;
        }), false);
        results.finalShortcutFromPlaybackCancelled = true;
        await mark("final-candidate-export");
        const finalMp4 = join(root, "Verified final.mp4");
        await press("Export MP4");
        await announceDialog(ctx, "Export verified MP4", finalMp4);
        const started = Date.now();
        await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')", 600_000);
        const created = await stat(finalMp4);
        results.finalExportObservedMs = Date.now() - Math.max(started, created.birthtimeMs);
        results.finalExportBytes = created.size;
        const info = JSON.parse(ff("ffprobe", ["-v", "error", "-count_frames", "-show_entries", "stream=codec_name,nb_read_frames", "-of", "json", finalMp4]));
        assert.deepEqual(info.streams.map(stream => stream.codec_name), ["h264", "aac"]);
        assert.equal(Number(info.streams[0].nb_read_frames), 286);
        ff("ffmpeg", ["-v", "error", "-xerror", "-i", finalMp4, "-f", "null", "-"]);
        assert.deepEqual(await digest(), before);
        await manualAccessibility();
      }
      return;
    }
    await go("Home"); await capture("01-home");
    await go("Settings"); await capture("04-settings");
    await go("Help"); await capture("05-help");
    if (visualAudit) {
      await go("Download"); await capture("02-download-empty");
      if (creatorCandidate) {
        await press("Add batch links");
        await waitFor("document.activeElement?.id === 'batch'");
        results.emptyQueueKeyboardFocus = "batch";
        await press("Single link");
      }
      await field("#url", "http://127.0.0.1/creator-qa");
      await press("Analyze");
      await waitFor("Boolean(document.querySelector('main [role=alert]')?.textContent)", 12_000, true);
      await capture("10a-download-error");
      await field("#url", "");
    }
    const studioOnly = process.env.XEN_TEST_COMPOSITION_STUDIO_ONLY === "1";
    let ids = [];
    if (!studioOnly) {
      await go("Download");
      await press("Batch links");
      await field("#batch", "https://raw.githubusercontent.com/mdn/learning-area/refs/heads/main/accessibility/multimedia/rabbit320.mp4\n" + ctx.source, "HTMLTextAreaElement");
      await press("Add to queue");
      await waitFor("document.querySelectorAll('.job[data-phase=Queued]').length === 2");
      ids = (await call("snapshot")).queue.map(job => job.id);
      await press("Start / resume");
      const active = "Boolean(document.querySelector('.job[data-phase=Analyzing],.job[data-phase=Downloading],.job[data-phase=Processing]'))";
      await waitFor(active);
      await capture("09-download-progress");
      await go("Studio");
      if (!visualAudit) await waitFor("document.querySelector('[data-workspace=Studio]').getAttribute('aria-current') === 'page' && " + active);
    } else {
      await go("Studio");
    }
    await capture("03-studio-empty");
    await measureFold("empty");
    await mark("concurrent-import");
    await pick("Import video", "Import video", source);
    await waitFor("document.querySelector('video')?.readyState >= 1");
    assert.equal((await view()).media.filename, "Audio.mkv");
    await evaluate("window.scrollTo(0,0)");
    await capture("06-studio-imported");
    await measureFold("imported");
    if (creatorCandidate) {
      await activate("document.querySelector('[data-studio-section=trim]')");
      await waitFor("document.activeElement?.id === 'trim-heading'");
      results.trimJumpFocus = "trim-heading";
      await current().key("Tab");
      assert.equal(await evaluate("document.activeElement.id"), "trim-start");
      results.trimNextTab = "trim-start";
      await evaluate("window.scrollTo(0,0)");
    }
    if (visualAudit) {
      await activate("Array.from(document.querySelectorAll('.studio-preview button')).find(b => b.textContent === 'Play')");
      await waitFor("!document.querySelector('video').paused && document.querySelector('video').currentTime > 0.08");
      await capture("07-studio-playback");
      await press("Pause");
    }

    await pick("Add intro image", "Choose intro image", paths["Intro.png"]);
    await waitFor("document.querySelector('.image-card img')?.naturalWidth > 0");
    if (mission014) {
      for (const mode of ["fill", "center", "fit"]) {
        await field("#intro-mode", mode, "HTMLSelectElement", "change");
        await press("Apply intro settings");
        await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Image settings applied')");
        assert.equal((await view()).intro.mode, mode);
      }
      results.imageModes = ["fill", "center", "fit"];
    }
    await field("#trim-start", "1"); await field("#trim-end", "3.5");
    await activate("document.querySelector('#trim-end')");
    await waitFor("document.querySelector('#trim-start')?.value === '00:00:01.000000'");
    if (mission011) {
      await field("#trim-start", "6");
      await activate("document.querySelector('#trim-start')");
      await waitFor("Boolean(document.querySelector('.studio-page [role=alert]')?.textContent)", 10000, true);
      assert.equal(await evaluate("document.querySelector('.studio-page [role=alert]').tabIndex"), 0);
      await evaluate("window.scrollTo(0,0)");
      await capture("10b-studio-error");
      await field("#trim-start", "1");
    }
    await pick("Add outro image", "Choose outro image", paths["Outro.jpg"]);
    await waitFor("document.querySelectorAll('.image-card img').length === 2");
    await field("#outro-duration", "4.033");
    await field("#outro-mode", "center", "HTMLSelectElement", "change");
    await press("Apply outro settings");
    assert.equal((await view()).outro.durationMs, 4033);

    const ax = new Set((await current().accessibility()).filter(node => !node.ignored).map(node => node.name?.value));
    for (const label of ["Intro duration in seconds", "Intro display mode", "Outro duration in seconds", "Outro display mode", "Preview composition", "Export MP4"]) assert.ok(ax.has(label), "Missing name: " + label);
    await evaluate("document.querySelector('#intro-duration').focus()");
    await current().key("Tab");
    assert.equal(await evaluate("document.activeElement.id"), "intro-mode");
    assert.equal(await evaluate("document.activeElement.matches(':focus-visible')"), true);
    results.defaultDevicePixelRatio = await evaluate("window.devicePixelRatio");
    results.webViewWidths = [];
    for (const [width, height] of [[960, 600], [760, 600], [580, 740]]) {
      await current().viewport(width, height);
      const dimensions = await evaluate("[document.documentElement.clientWidth, document.documentElement.scrollWidth]");
      assert.ok(dimensions[1] <= dimensions[0] + 1, "Horizontal page overflow at " + width);
      results.webViewWidths.push(width);
    }
    await press("Hide inspector");
    await waitFor("Boolean(Array.from(document.querySelectorAll('button')).find(b => b.textContent === 'Show inspector'))");
    assert.ok(await evaluate(button("Export MP4") + "?.offsetWidth > 0"));
    await current().mediaFeatures([
      { name: "forced-colors", value: "active" },
      { name: "prefers-reduced-motion", value: "reduce" },
    ]);
    assert.ok(await evaluate("matchMedia('(forced-colors: active)').matches && matchMedia('(prefers-reduced-motion: reduce)').matches"));
    await current().screenshot(join(root, "studio-narrow-forced-colors.png"));
    await current().mediaFeatures([]);
    await current().viewport();
    results.emulatedForcedColorsAndReducedMotion = true;

    await mark("composition-preview");
    await press("Preview composition");
    await waitFor("document.querySelector('video[aria-label=\"Composition preview\"]')?.readyState >= 2");
    let snapshot = await view();
    assert.deepEqual(snapshot.composition.segments.map(segment => [segment.name, segment.startUs, segment.endUs]),
      [["Intro", 0, 3000000], ["Video", 3000000, 5500000], ["Outro", 5500000, 9533333]]);
    await press("Play");
    await waitFor("document.querySelector('video').currentTime > 5.6", 15_000);
    await press("Pause");
    const seek = [];
    for (const [t, expected] of [[0.4, 0.4], [3.3, 3.3], [8.2, 8.2], [1.7, 1.7], [6.2, 6.2]]) {
      const start = Date.now();
      await field(".studio-position input", String(t));
      await waitFor("!document.querySelector('video').seeking && Math.abs(document.querySelector('video').currentTime - " + expected + ") < 0.06", 5000);
      seek.push(Date.now() - start);
    }
    results.seekMs = seek;

    if (mission010) {
      const requested = current().requestClose();
      await waitFor("document.querySelector('dialog')?.open", 17_000, true);
      await current().key("Escape");
      await waitFor("!document.querySelector('dialog')?.open", 4000, true);
      assert.equal((await view()).dirty, true);
      assert.equal(current().child.exitCode, null);
      results.unsavedCloseEscape = (await requested).output;
      console.log("The real close request opened the unsaved prompt. Escape preserved the project.");
    }
    await pick("Save project", "Save XEN project", saved);
    await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Project saved')");
    const model = JSON.parse(await readFile(saved, "utf8"));
    assert.equal(model.schemaVersion, 2);
    assert.deepEqual([model.intro.durationMs, model.outro.durationMs, model.outro.mode], [3000, 4033, "center"]);
    assert.ok(!JSON.stringify(model).includes(root));

    await mark("composition-export");
    if (visualAudit) {
      await press("Export MP4");
      await announceDialog(ctx, "Export verified MP4", output);
      await waitFor("['Rendering','Verifying'].includes(document.querySelector('.studio-operation strong')?.textContent)", 600_000);
      await capture("08-studio-export");
    } else {
      await pick("Export MP4", "Export verified MP4", output);
    }
    await waitFor("document.querySelector('.studio-notice')?.textContent.includes('Verified MP4 saved')", 120_000);
    await capture("10c-studio-complete");
    results.export = JSON.parse(ff("ffprobe", ["-v", "error", "-count_frames", "-show_entries", "stream=codec_name,nb_read_frames:format=duration,size", "-of", "json", output]));
    assert.equal(results.export.streams[0].codec_name, "h264");
    assert.equal(Number(results.export.streams[0].nb_read_frames), 286);
    assert.equal(results.export.streams[1].codec_name, "aac");
    assert.ok(Math.abs(Number(results.export.format.duration) - 9.533333) < 0.08);
    ff("ffmpeg", ["-v", "error", "-xerror", "-i", output, "-f", "null", "-"]);
    await current().screenshot(join(root, "composition-export.png"));
    if (creatorCandidate) {
      const cancelled = join(root, "Cancelled composition.mp4");
      await evaluate(button("Save project") + ".focus()");
      await current().key("e", 2);
      await announceDialog(ctx, "Export verified MP4", cancelled);
      await waitFor("document.querySelector('.studio-operation strong')?.textContent === 'Rendering'", 600_000);
      await press("Cancel operation");
      await waitFor("document.querySelector('.studio-notice')?.textContent === 'Export cancelled.' && !document.querySelector('.studio-operation')");
      assert.equal(await stat(cancelled).then(() => true, error => {
        if (error.code === "ENOENT") return false;
        throw error;
      }), false);
      const evidence = await evaluate(`(() => {
        const rows = window.studioAccessibilityTrace;
        const requests = rows.filter(row => row.kind === "ipc-request" && row.value.command === "studio_cancel");
        const replies = rows.filter(row => row.kind === "ipc-response" && row.value.status === "cancelled");
        const announcements = rows.filter(row => row.kind === "live-addition" && row.value === "Export cancelled.");
        return { requests, replies, announcements, focus: document.activeElement?.textContent };
      })()`);
      assert.equal(evidence.requests.length, 1);
      assert.equal(evidence.replies.length, 1);
      assert.equal(evidence.announcements.length, 1);
      assert.equal(evidence.requests[0].value.operationId, evidence.replies[0].value.operationId);
      assert.equal(evidence.focus, "Save project");
      results.cancellation = evidence;
      await capture("10e-studio-cancelled");
    }

    if (!studioOnly) {
      await go("Download");
      await waitFor("document.querySelectorAll('.job').length === 0", 150000);
      const completed = await call("snapshot");
      assert.ok(ids.every(id => completed.history.filter(entry => entry.id === id).length === 1));
      results.downloads = completed.history.filter(entry => ids.includes(entry.id)).length;
      await capture("10d-download-complete");
      await go("Studio");
    }
    snapshot = await view();
    assert.deepEqual([snapshot.projectName, snapshot.intro.durationMs, snapshot.outro.durationMs, snapshot.trim.endUs], ["Composition", 3000, 4033, 3500000]);
    assert.deepEqual(await digest(), before);
    results.sourcesUnchanged = true;
    console.log(studioOnly ? "Critical Studio composition passed." : "Critical composition and Download workflow passed.");

    if (mission010) {
      await evaluate("document.querySelector('#trim-start').focus()");
      console.log("Use physical Ctrl+Shift+S from the trim-start field.");
      await selectedDialog(ctx, "Save XEN project", copy, false, "Control_L+Shift_L+s");
      results.shortcutFromTrim = true;
      await evaluate("document.querySelector('.studio-position input').focus()");
      console.log("Use physical Ctrl+Shift+S from the playback slider, then Escape.");
      await selectedDialog(ctx, "Save XEN project", join(root, "Cancelled shortcut.xenproj"), false, "Control_L+Shift_L+s");
      results.shortcutFromPlaybackCancelled = true;
    } else {
      await pick("Save As", "Save XEN project", copy);
    }
    await waitFor("document.querySelector('.shell-context').textContent.includes('Composition copy')");
    assert.deepEqual(JSON.parse(await readFile(copy, "utf8")), model);
    results.savedAs = true;
    if (mission011) console.log("Ready for direct Windows accessibility checks.");
    await manualAccessibility();
    if (traceAccessibility) {
      const trace = await evaluate("window.studioAccessibilityTrace");
      await writeFile(join(root, "studio-accessibility-trace.json"), JSON.stringify(trace, null, 2));
    }
    if (mission010) {
      await field(".studio-position input", "0");
      await press("Play");
      await waitFor("!document.querySelector('video').paused");
    }
    results.shutdownMs = await current().close(true, mission010 ? "during Studio playback" : "Studio");
    replace(await launch());
    await waitFor("Boolean(document.querySelector('[data-workspace=Studio]'))");
    await verifyReopen();
  } finally {
    try { await profile.stop(); }
    finally { await writeFile(join(root, "composition-results.json"), JSON.stringify(results, null, 2)); }
  }
}
