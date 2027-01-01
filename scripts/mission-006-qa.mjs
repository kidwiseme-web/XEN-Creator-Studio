import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { open, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";

const fixtures = [
  ["YouTube", "https://www.youtube.com/watch?v=aqz-KE-bpKQ", 360, /Big Buck Bunny/i],
  ["YouTube Shorts", "https://www.youtube.com/shorts/M_zFESTGbrs", null, /singularity/i],
  ["Facebook Videos", "https://www.facebook.com/USGSVolcanoes/videos/2047215991973618/", null, /USGS|K.lauea/i],
  ["Facebook Reels", "https://www.facebook.com/reel/1056346190744779/", null, /NASA|Menon/i],
  ["Instagram Reels", "https://www.instagram.com/reel/DeTUk4sDSp-/", null, /NASA/i],
  ["TikTok", "https://www.tiktok.com/@nasa/video/7310845839476092206", null, /NASA|chamber/i],
  ["X", "https://x.com/USGSVolcanoes/status/1600252502217211904", 720, /fissure 3/i],
  ["Reddit", "https://www.reddit.com/r/space/comments/lpx9c7/perseverance_rovers_descent_and_touchdown_on_mars/", null, /Perseverance/i],
  ["Vimeo", "https://vimeo.com/59785024", 360, /Sintel/i],
];

function packagedProbe(exe, path) {
  const probe = spawnSync(join(dirname(exe), "tools", "ffprobe.exe"), [
    "-v", "error", "-count_packets",
    "-show_entries", "stream=codec_type,codec_name,nb_read_packets,height:format=duration,format_name",
    "-of", "json", path,
  ], { encoding: "utf8", windowsHide: true, timeout: 20000 });
  assert.equal(probe.status, 0, probe.stderr);
  return JSON.parse(probe.stdout);
}

export async function profiler(project, root, shell) {
  const control = join(root, "profile-control.txt");
  await writeFile(control, "");
  const file = await open(join(root, "process-tree.ndjson"), "w");
  const child = spawn(shell, ["-NoProfile", "-NonInteractive", "-File", join(project, "scripts", "profile-tree.ps1"),
    "-Control", control], { windowsHide: true, stdio: ["ignore", file.fd, "inherit"] });
  const exited = new Promise((resolve, reject) => { child.once("exit", resolve); child.once("error", reject); });
  async function writeControl(value) {
    for (let attempt = 0; ; attempt++) {
      try { return await writeFile(control, value); }
      catch (error) {
        if (!["EBUSY", "EPERM"].includes(error.code) || attempt === 7) throw error;
        await delay(25);
      }
    }
  }
  return {
    async mark(label, pid) { await writeControl(label + "|" + pid); },
    async stop() {
      try { await writeControl("stop"); }
      catch (error) {
        child.kill();
        await file.close();
        throw error;
      }
      const status = await Promise.race([exited, delay(7000, "timeout", { ref: false })]);
      if (status === "timeout") child.kill();
      await file.close();
      assert.equal(status, 0, "Process sampler did not exit cleanly.");
    },
  };
}

async function clipboardChecks({ evaluate, button, waitFor, project, shell, source, call }) {
  const child = spawn(shell, ["-NoProfile", "-NonInteractive", "-Sta", "-File", join(project, "scripts", "clipboard-qa.ps1")],
    { windowsHide: true, stdio: ["pipe", "pipe", "inherit"] });
  const exited = new Promise((resolve, reject) => { child.once("exit", resolve); child.once("error", reject); });
  const messages = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  let inputError;
  child.stdin.on("error", error => { inputError = error; });
  const send = async command => {
    await new Promise((resolve, reject) => {
      child.stdin.write(command + "\n", error => error ? reject(error) : resolve());
    });
    const reply = await messages.next();
    assert.equal(reply.value, "ok", "Clipboard fixture did not accept the command.");
  };
  const text = value => send("text " + Buffer.from(value).toString("base64"));
  const click = name => evaluate(button(name) + ".click()");
  const paste = () => click("Paste link(s)");
  const setErrorExpected = pattern => {
    return waitFor("new RegExp(" + JSON.stringify(pattern) + ", 'i').test(document.querySelector('main[aria-labelledby=download-heading] [role=alert]')?.textContent || '')", 6000, true);
  };
  try {
    assert.equal((await messages.next()).value, "ready");
    await click("Single link");
    const optIn = "Array.from(document.querySelectorAll('label')).find(l => l.textContent.includes('Clipboard shortcut')).querySelector('input')";
    assert.equal(await evaluate(button("Paste link(s)") + " === undefined"), true);
    const before = (await call("snapshot")).history.length;
    await text(source);
    await evaluate(optIn + ".click()");
    assert.equal(await evaluate("document.querySelector('#url').value"), "");
    await paste();
    await waitFor("document.querySelector('#url')?.value === " + JSON.stringify(source));
    assert.equal(await evaluate("document.querySelector('.media-heading') === null"), true);

    for (const fixture of ["ftp://example.org/unsupported", "plain text from the fixture"]) {
      await text(fixture);
      await paste();
      try {
        await setErrorExpected("no valid HTTPS links");
      } catch (error) {
        const observed = await evaluate("document.querySelector('main[aria-labelledby=download-heading] [role=alert]')?.textContent || ''");
        if (!/clipboard is busy/i.test(observed)) throw error;
        console.log("Windows reported a busy clipboard after replacing the fixture. Retrying Paste link(s).");
        await paste();
        await setErrorExpected("no valid HTTPS links");
      }
    }
    await send("empty");
    await paste();
    await setErrorExpected("does not contain text|empty");
    const other = "https://raw.githubusercontent.com/mdn/learning-area/refs/heads/main/accessibility/multimedia/rabbit320.mp4";
    await text(source + "\n" + other);
    await paste();
    await waitFor("document.querySelector('#batch')?.value.split('\\n').length === 2", 6000, true);
    assert.equal((await call("snapshot")).queue.length, 0);
    assert.equal((await call("snapshot")).history.length, before);

    await send("lock");
    await assert.rejects(call("read_clipboard"), /clipboard is busy/i);
    await paste();
    await setErrorExpected("clipboard is busy");
    await send("unlock");
    await evaluate(optIn + ".click()");
    await waitFor(button("Paste link(s)") + " === undefined", 6000, true);
    await click("Single link");
  } finally {
    if (child.exitCode === null && !child.stdin.destroyed) child.stdin.end("restore\n");
    const reply = await messages.next();
    const code = await exited;
    assert.equal(code, 0, "Clipboard fixture ended unexpectedly." + (inputError ? " " + inputError.message : ""));
    assert.equal(reply.value, "restored", "The original clipboard was not restored.");
  }
  console.log("Actual Windows clipboard passed valid link, unsupported scheme, plain text, empty, multiline, busy, opt-in and restore checks.");
}

export async function mission006(ctx) {
  const { root, output, exe, project, source, portableEnv, launch, crash, replace, button, evaluate, waitFor, call, updateInput } = ctx;
  const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
  if (process.env.XEN_TEST_MISSION006_SUPPLEMENTAL === "1") {
    await clipboardChecks({ evaluate, button, waitFor, project, shell, source, call });
    const profile = await profiler(project, root, shell);
    try {
      await profile.mark("mp3-conversion", ctx.current().child.pid);
      const id = await evaluate("window.__TAURI_INTERNALS__.transformCallback(() => {})");
      const shortFixture = process.env.XEN_TEST_MISSION013 === "1" || process.env.XEN_TEST_MISSION014 === "1";
      const result = await call("download", {
        url: shortFixture ? source : fixtures[0][1], mode: "mp3", height: null, progress: "__CHANNEL__:" + id, destination: output,
      });
      const probe = packagedProbe(exe, result.entry.path);
      assert.equal(result.entry.container, "mp3");
      assert.equal(probe.streams.length, 1);
      assert.equal(probe.streams[0].codec_type, "audio");
      assert.equal(probe.streams[0].codec_name, "mp3");
      assert.ok(Number(probe.streams[0].nb_read_packets) > 0);
      const duration = Number(probe.format.duration);
      assert.ok(shortFixture ? duration > 7 && duration < 9 : duration > 630);
      console.log("Portable MP3 conversion verified, " + probe.format.duration + " seconds, " + result.entry.size + " bytes.");
      console.log("Supplemental profiling directory: " + root);
    } finally {
      await profile.stop();
    }
    return;
  }
  const profile = await profiler(project, root, shell);
  const mark = stage => profile.mark(stage, ctx.current().child.pid);
  const click = name => evaluate(button(name) + ".click()");
  const phases = phase => "document.querySelectorAll('.job[data-phase=" + phase + "]').length";
  const paste = urls => updateInput("#batch", urls.join("\n"), "HTMLTextAreaElement", "input");
  const snapshot = () => call("snapshot");
  async function restart(force) {
    if (force) await crash(ctx.current());
    else await ctx.current().close(true);
    replace(await launch());
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + JSON.stringify(output));
  }
  try {
    await mark("idle");
    await delay(3500);
    const initialHistory = (await snapshot()).history.length;
    const direct = "https://raw.githubusercontent.com/mdn/learning-area/refs/heads/main/accessibility/multimedia/rabbit320.mp4";
    await click("Batch links");
    await paste([source, direct]);
    await click("Add to queue");
    await waitFor(phases("Queued") + " === 2");
    const first = (await snapshot()).queue;
    await restart(false);
    assert.deepEqual((await snapshot()).queue, first);
    await delay(1000);
    assert.equal(await evaluate(phases("Analyzing") + " + " + phases("Downloading")), 0);
    console.log("Pending queue, order, mode and destination survived restart in paused state.");

    await mark("crash-analysis");
    await click("Start / resume");
    await waitFor(phases("Analyzing") + " === 1");
    await restart(true);
    let restored = (await snapshot()).queue;
    assert.deepEqual(restored.map(job => [job.id, job.phase]), [[first[0].id, "Interrupted"], [first[1].id, "Queued"]]);
    assert.equal((await snapshot()).history.length, initialHistory);
    console.log("Forced application termination during analysis restored an interrupted job and did not start the next URL.");

    await mark("crash-transfer");
    await click("Start / resume");
    await waitFor(phases("Downloading") + " === 1");
    const stageDeadline = Date.now() + 12000;
    const settings = portableEnv.XEN_DEV_APP_DATA_DIR && join(portableEnv.XEN_DEV_APP_DATA_DIR, "settings.json");
    const mission016 = process.env.XEN_TEST_MISSION016 === "1";
    let stagedPayload = false;
    for (;;) {
      const activeStages = (await readdir(output)).filter(name => name.startsWith(".xen-job-"));
      if (!settings && activeStages.length) break;
      const journal = settings && JSON.parse(await readFile(settings, "utf8")).recovery;
      const activeStage = journal && activeStages.find(name => journal.staging.endsWith(name));
      if (activeStage && (!mission016 || journal.ownership?.directory)) {
        stagedPayload = (await readdir(join(output, activeStage)).catch(error => {
          if (error.code === "ENOENT") return [];
          throw error;
        })).length > 0;
        break;
      }
      if (Date.now() > stageDeadline) throw Error("Expected an active stage and its durable receipt before process termination.");
      await delay(40);
    }
    await restart(true);
    restored = (await snapshot()).queue;
    assert.ok(restored.every(job => job.phase === "Interrupted"));
    assert.equal((await snapshot()).history.length, initialHistory);
    const files = await readdir(output);
    if (!mission016 || stagedPayload) {
      assert.ok(files.some(name => name.startsWith(".xen-interrupted-")));
    }
    assert.ok(!files.some(name => name.startsWith(".xen-job-")));
    console.log("Forced termination recovered the journaled stage and preserved completed history. " +
      (stagedPayload ? "Staged payload was observed." : "The stage was observed before payload appeared."));

    await mark("batch");
    await click("Retry");
    await waitFor(phases("Queued") + " === 1");
    await click("Retry");
    await waitFor(phases("Queued") + " === 2");
    await click("Start / resume");
    await waitFor("document.querySelectorAll('.job').length === 0", 100000);
    assert.equal((await snapshot()).history.length, initialHistory + 2);
    console.log("Manual retry of both interrupted jobs finished in the ordinary one-job queue.");

    if (process.env.XEN_TEST_PLAYLIST_URL) {
      await mark("playlist");
      await click("Single link");
      await updateInput("#url", process.env.XEN_TEST_PLAYLIST_URL, "HTMLInputElement", "input");
      await click("Preview playlist");
      await waitFor("document.querySelector('.playlist h2')?.textContent", 95000);
      assert.equal((await snapshot()).queue.length, 0);
      const count = await evaluate("document.querySelectorAll('.playlist-list li').length");
      assert.ok(count > 0 && count <= 100);
      const title = await evaluate("document.querySelector('.playlist h2').textContent");
      await evaluate("document.querySelector('.playlist-list input:not(:disabled)').click()");
      await click("Add selected (1)");
      await waitFor(phases("Queued") + " === 1");
      assert.equal((await snapshot()).queue.length, 1);
      await ctx.current().screenshot(join(root, "playlist.png"));
      await click("Remove");
      await waitFor("document.querySelectorAll('.job').length === 0");
      console.log("Live playlist preview and selective enqueue passed: " + title + ", " + count + " shown.");
    }

    if (process.env.XEN_TEST_CLIPBOARD === "1") {
      await mark("clipboard");
      await updateInput("#url", "", "HTMLInputElement", "input");
      try { await clipboardChecks({ evaluate, button, waitFor, project, shell, source, call }); }
      catch (error) { console.error("Windows clipboard validation failed: " + error.stack); process.exitCode = 1; }
    }

    const evidence = [];
    const explicitPlatforms = process.env.XEN_TEST_PLATFORM_FILTER?.split(",");
    const requestedFixtures = explicitPlatforms ? fixtures.filter(([platform]) => explicitPlatforms.includes(platform)) : process.env.XEN_TEST_MISSION009 === "1" ? fixtures.filter(([platform]) => !["TikTok", "Reddit", "Vimeo"].includes(platform)) : fixtures;
    for (const [platform, url, height, titlePattern] of requestedFixtures) {
      const row = { platform, url };
      let analyzed = false;
      try {
        await mark("metadata-" + platform);
        const media = await call("analyze", { url });
        analyzed = true;
        row.metadata = { title: media.title, duration: media.duration, platform: media.platform,
          resolutions: media.resolutions, formats: media.formats };
        assert.match(media.title, titlePattern);
        await mark("download-" + platform);
        const id = await evaluate("window.__TAURI_INTERNALS__.transformCallback(() => {})");
        const result = await call("download", { url, mode: "mp4", height, progress: "__CHANNEL__:" + id, destination: output });
        const entry = result.entry;
        const probe = packagedProbe(exe, entry.path);
        const size = (await stat(entry.path)).size;
        assert.ok(size > 0 && size === entry.size);
        const video = probe.streams.find(stream => stream.codec_type === "video" && Number(stream.nb_read_packets) > 0);
        const audio = probe.streams.find(stream => stream.codec_type === "audio" && Number(stream.nb_read_packets) > 0);
        assert.ok(video && audio);
        assert.ok(Number(probe.format.duration) > 0);
        if (media.duration != null) assert.ok(Math.abs(Number(probe.format.duration) - media.duration) < 2);
        Object.assign(row, { status: "VERIFIED", size, output: entry.container, duration: Number(probe.format.duration), video, audio });
      } catch (error) {
        row.error = error.message;
        if (/restricts access|rate.limit|limiting requests|authentication|account|blocked from accessing|denied access/i.test(row.error)) row.status = "BLOCKED";
        else row.status = analyzed ? "METADATA ONLY" : "FAILED";
      }
      evidence.push(row);
      await writeFile(join(root, "platform-results.json"), JSON.stringify(evidence, null, 2));
      console.log("Platform " + platform + ": " + row.status + (row.error ? " — " + row.error : " — " + row.size + " bytes"));
    }
    await mark("idle-after");
    await delay(3500);
    const saved = (await snapshot()).history.find(entry => entry.title === "rabbit320");
    assert.ok(saved);
    await call("open_download", { id: saved.id, reveal: false });
    await call("open_download", { id: saved.id, reveal: true });
    await mark("shutdown");
    await ctx.current().close(true);
    await delay(1000);
    replace(await launch());
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + JSON.stringify(output));
    console.log("Portable shell actions and normal application shutdown passed.");
    console.log("Mission 006 evidence directory: " + root);
  } finally {
    await profile.stop();
  }
}
