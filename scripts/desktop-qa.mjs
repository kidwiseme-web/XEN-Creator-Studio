import assert from "node:assert/strict";
import { libraryQa } from "./library-qa.mjs";
import { mission006 } from "./mission-006-qa.mjs";
import { compositionQa } from "./composition-qa.mjs";
import { announceDialog, studioQa } from "./studio-qa.mjs";
import { appearanceQa } from "./appearance-qa.mjs";
import { installedFaultsQa, updaterQa } from "./update-qa.mjs";
import { legacyProjectQa, sequenceExportQa, sequenceQa } from "./sequence-qa.mjs";
import { execFile, spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rename, rm, rmdir, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const project = resolve(import.meta.dirname, "..");
assert.ok(process.env.XEN_DESKTOP_EXE && process.env.XEN_TEST_ORIGIN, "Run the desktop tests through integration.mjs.");
const exe = resolve(process.env.XEN_DESKTOP_EXE);
const origin = process.env.XEN_TEST_ORIGIN;
const mission = process.env.XEN_TEST_MISSION022_LIBRARY === "1" ? "022" : process.env.XEN_TEST_MISSION016 === "1" ? "016" : process.env.XEN_TEST_MISSION015 === "1" ? "015" : process.env.XEN_TEST_MISSION014 === "1" ? "014" : process.env.XEN_TEST_MISSION013 === "1" ? "013" : process.env.XEN_TEST_MISSION012 === "1" ? "012" : process.env.XEN_TEST_MISSION011 === "1" ? "011" : process.env.XEN_TEST_MISSION010 === "1" ? "010" : process.env.XEN_TEST_COMPOSITION === "1" ? "009" : process.env.XEN_TEST_STUDIO === "1" ? "008" : "006";
const testRoot = process.env.XEN_TEST_DESKTOP_ROOT || join(project, ".toolchain");
const root = join(testRoot, "mission-" + mission + "-qa-" + Date.now());
const output = join(root, "Téléchargements 雨 espace");
await mkdir(output, { recursive: true });
const source = "https://github.com/mdn/learning-area/raw/refs/heads/main/accessibility/multimedia/rabbit320.mp4";

const portableEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
  /^(SystemRoot|windir|SystemDrive|TEMP|TMP|USERPROFILE|APPDATA|LOCALAPPDATA|OS|ComSpec|PATHEXT|ProgramData|ProgramFiles(?:\(x86\))?|ProgramW6432|CommonProgramFiles(?:\(x86\))?|CommonProgramW6432|PUBLIC|ALLUSERSPROFILE|USERNAME|USERDOMAIN|HOMEDRIVE|HOMEPATH|PROCESSOR_ARCHITECTURE)$/i.test(key)));
if ((["012", "013", "014", "015", "016"].includes(mission)) && process.env.XEN_STUDIO_APPCONTAINER === "1") {
  portableEnv.XEN_STUDIO_APPCONTAINER = "1";
}
portableEnv.PATH = join(process.env.SystemRoot, "System32") + ";" + process.env.SystemRoot;

const freshSettings = process.env.XEN_TEST_FRESH_SETTINGS === "1";
const updaterLane = ["Updater", "InstalledFaults"].includes(process.env.XEN_TEST_MISSION021_MODE);
const productionInstalled = process.env.XEN_TEST_MISSION021B_INSTALLED === "1";
const productionMigration = process.env.XEN_TEST_MISSION021_MODE === "ProductionMigration";
const readOnlyProfile = updaterLane || productionMigration;
const isolatedAppData = productionInstalled ? join(process.env.LOCALAPPDATA, "local.xen.media-downloader")
  : updaterLane ? join(process.env.LOCALAPPDATA, "local.xen.media-downloader.pilot")
  : ["013", "014", "015", "016"].includes(mission) ? join(root, "app-data") : null;
if (productionInstalled) {
  assert.equal((await lstat(isolatedAppData)).isSymbolicLink(), false);
  const proof = (await readFile(join(isolatedAppData, ".mission-021b-disposable"), "utf8")).trim();
  assert.ok(/^[a-f0-9]{32}$/.test(proof) && proof === process.env.XEN_TEST_MISSION021B_PROOF,
    "Installed testing requires the disposable XEN profile.");
} else if (isolatedAppData) {
  await mkdir(isolatedAppData, { recursive: updaterLane });
  portableEnv.XEN_DEV_APP_DATA_DIR = isolatedAppData;
}
const settingsPath = join(isolatedAppData ?? join(process.env.LOCALAPPDATA, "local.xen.media-downloader"), "settings.json");
const settingsBackup = settingsPath + ".mission-006-recovery";

let installedDebugPort;
async function launch() {
  const reservation = createServer();
  let port = installedDebugPort;
  if (!port) {
    await new Promise((ready, reject) => {
      reservation.once("error", reject);
      reservation.listen(0, "127.0.0.1", ready);
    });
    port = reservation.address().port;
    await new Promise((ready) => reservation.close(ready));
    if (productionInstalled) installedDebugPort = port;
  }
  const startedAt = performance.now();
  const child = spawn(exe, [], {
    cwd: dirname(exe), stdio: "ignore",
    env: { ...portableEnv,
      WEBVIEW2_USER_DATA_FOLDER: join(root, "webview"),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-address=127.0.0.1 --remote-debugging-port=" + port,
    },
  });
  let launchError, socket;
  child.once("error", (error) => { launchError = error; });
  const requestClose = () => {
    const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
    const request = "(Get-Process -Id " + child.pid + " -ErrorAction Stop).CloseMainWindow()";
    const sentAt = performance.now();
    return new Promise(resolve => {
      execFile(shell, ["-NoProfile", "-NonInteractive", "-Command", request],
        { encoding: "utf8", env: portableEnv, windowsHide: true, timeout: 20_000 },
        (error, stdout, stderr) => resolve({
          status: error?.code, signal: error?.signal, output: stdout.trim(),
          error: stderr.trim(), fault: error?.message, elapsedMs: Math.round(performance.now() - sentAt),
        }));
    });
  };
  const close = async (requireGraceful = false, scenario = "normal") => {
    if (child.exitCode === null && !child.signalCode && child.pid) {
      const sentAt = performance.now();
      const exited = new Promise((done) => child.once("exit", () => done(Math.round(performance.now() - sentAt))));
      const requested = requestClose();
      // The native exit and the PowerShell caller are independent signals.
      const elapsed = await Promise.race([exited, delay(13_000, null, { ref: false })]);
      if (elapsed !== null) {
        socket?.close();
        assert.equal(child.exitCode, 0);
        console.log("Shutdown " + scenario + ": " + elapsed + " ms, exit 0, PID " + child.pid);
        return elapsed;
      }
      const diagnostics = await requested;
      if (child.exitCode === 0) {
        socket?.close();
        const elapsed = await exited;
        console.log("Shutdown " + scenario + ": " + elapsed + " ms, exit 0 after helper wait.", diagnostics);
        return elapsed;
      }
      if (requireGraceful) console.error("Graceful close diagnostics", { pid: child.pid, ...diagnostics });
      socket?.close();
      child.kill();
      assert.notEqual(await Promise.race([exited, delay(8000, null, { ref: false })]), null, "Test process remained running.");
      assert.ok(!requireGraceful, "Expected XEN to close normally.");
    }
    socket?.close();
  };
  try {
    let target;
    for (let attempt = 0; attempt < 90 && !target; attempt++) {
      if (launchError) throw launchError;
      if (child.exitCode !== null) throw Error("The desktop process exited: " + child.exitCode);
      try {
        const targets = await (await fetch("http://127.0.0.1:" + port + "/json/list")).json();
        target = targets.find((entry) => entry.type === "page" && (
          ["XEN Media Downloader", "XEN Creator Studio"].includes(entry.title) || /^(http:\/\/tauri\.localhost|tauri:\/\/localhost)\//.test(entry.url)
        ));
      } catch {}
      if (!target) await delay(300);
    }
    assert.ok(target?.webSocketDebuggerUrl, "Could not attach to the test instance's WebView2.");
    socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((ready, reject) => {
      socket.addEventListener("open", ready, { once: true });
      socket.addEventListener("error", reject, { once: true });
    });
    const send = async (method, params) => {
        const id = nextId++;
        const message = await Promise.race([
          new Promise((ready) => {
            const handler = (event) => {
              const response = JSON.parse(event.data);
              if (response.id !== id) return;
              socket.removeEventListener("message", handler);
              ready(response);
            };
            socket.addEventListener("message", handler);
            socket.send(JSON.stringify({ id, method, params }));
          }),
          delay(60_000, null, { ref: false }),
        ]);
        assert.ok(message, "WebView evaluation timed out.");
        if (message.error) throw Error(message.error.message);
        if (message.result.exceptionDetails) throw Error(message.result.exceptionDetails.exception?.description ?? message.result.exceptionDetails.exception?.value ?? message.result.exceptionDetails.text);
        return message.result;
    };
    return {
      child, close, requestClose, startupMs: Math.round(performance.now() - startedAt),
      evaluate: async (expression) => (await send("Runtime.evaluate", {
        expression, awaitPromise: true, returnByValue: true, userGesture: true,
      })).result.value,
      key: async (key, modifiers = 0) => {
        const code = key === "Enter" ? 13 : key === "Escape" ? 27 : key === "ArrowUp" ? 38 : key === "ArrowDown" ? 40 : key === "Tab" ? 9 : key.length === 1 ? key.toUpperCase().charCodeAt(0) : 0;
        const identity = { key, code: key.length === 1 ? "Key" + key.toUpperCase() : key, modifiers, windowsVirtualKeyCode: code, nativeVirtualKeyCode: code };
        await send("Input.dispatchKeyEvent", { type: "keyDown", ...identity, ...(key === "Enter" ? { text: "\r" } : {}) });
        await send("Input.dispatchKeyEvent", { type: "keyUp", ...identity });
      },
      accessibility: async () => (await send("Accessibility.getFullAXTree", {})).nodes,
      mediaFeatures: async features => send("Emulation.setEmulatedMedia", { features }),
      viewport: async (width, height) => width
        ? send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false })
        : send("Emulation.clearDeviceMetricsOverride", {}),
      screenshot: async (path) => {
        const shot = await send("Page.captureScreenshot", { format: "png" });
        await writeFile(path, Buffer.from(shot.data, "base64"));
      },
    };
  } catch (error) {
    await close();
    throw error;
  }
}

let nextId = 1;
let desktop, previousFolder, restoreSettings = false, savedSettings = false;
const encoded = JSON.stringify;
const button = (name) => "Array.from(document.querySelectorAll('button')).find(b => b.textContent === " + encoded(name) + ")";
const call = (name, args = {}) => desktop.evaluate("window.__TAURI_INTERNALS__.invoke(" + encoded(name) + ", " + encoded(args) + ")");
async function waitFor(expression, limit = 50_000, allowError = false) {
  for (const deadline = Date.now() + limit; Date.now() < deadline;) {
    const result = await desktop.evaluate("({value: (" + expression + "), error:Array.from(document.querySelectorAll('[role=alert]')).find(el => el.textContent && !el.closest('[hidden]'))?.textContent})");
    if (result.error && !allowError) throw Error(result.error);
    if (result.value) return result.value;
    await delay(200);
  }
  throw Error("Desktop assertion timed out: " + expression);
}
function updateInput(selector, value, prototype, event) {
  return desktop.evaluate(`(() => {
    const field = document.querySelector(${encoded(selector)});
    Object.getOwnPropertyDescriptor(${prototype}.prototype, 'value').set.call(field, ${encoded(value)});
    field.dispatchEvent(new Event(${encoded(event)}, {bubbles: true}));
  })()`);
}
function probeMedia(path) {
  const probe = spawnSync(join(dirname(exe), "tools", "ffprobe.exe"), [
    "-v", "error", "-count_packets", "-show_entries", "stream=codec_name,codec_type,height,nb_read_packets",
    "-of", "json", path,
  ], { encoding: "utf8", env: portableEnv });
  assert.equal(probe.status, 0, probe.stderr);
  const streams = JSON.parse(probe.stdout).streams;
  const hasPackets = (stream) => Number(stream.nb_read_packets) > 0;
  return {
    video: streams.find(stream => stream.codec_type === "video" && hasPackets(stream)),
    audio: streams.find(stream => stream.codec_type === "audio" && hasPackets(stream)),
  };
}

async function analyze(url) {
  await updateInput("#url", url, "HTMLInputElement", "input");
  await waitFor(button("Analyze") + "?.disabled === false");
  await desktop.evaluate(button("Analyze") + ".click()");
  return waitFor("document.querySelector('.media-heading h2')?.textContent");
}

try {
  if (freshSettings) {
    const originalBackup = await stat(settingsBackup).catch(error => {
      if (error.code !== "ENOENT") throw error;
    });
    assert.equal(originalBackup, undefined, "Restore the previous settings before starting another fresh-profile test.");
    try {
      await rename(settingsPath, settingsBackup);
      savedSettings = true;
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
    restoreSettings = true;
  }
  desktop = await launch();
  if (process.env.XEN_TEST_MISSION022_LIBRARY === "1") {
    assert.ok(productionInstalled && freshSettings, "Media Library QA requires disposable installed-mode app data.");
    await libraryQa({ root, exe, button, call, waitFor, evaluate: script => desktop.evaluate(script), restart: async () => {
      await desktop.close(true, "library persistence");
      desktop = await launch();
    }});
  } else {
  const initial = await waitFor("document.querySelector('.folder-text span[title]')?.getAttribute('title')");
  if (!readOnlyProfile) previousFolder = process.env.XEN_TEST_RESTORE_FOLDER || initial;
  if (freshSettings) {
    assert.deepEqual((await call("snapshot")).history, []);
    if (process.env.XEN_TEST_EXPECTED_DEFAULT) {
      assert.equal(initial, process.env.XEN_TEST_EXPECTED_DEFAULT);
    }
    console.log("Fresh settings loaded the Windows Downloads default with empty history.");
  }
  if (!readOnlyProfile) {
    assert.equal(await call("set_folder", { folder: output }), output);
    await desktop.evaluate("location.reload()");
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + encoded(output));
  }

  if (process.env.XEN_TEST_WINDOWS_FILESYSTEM === "1") {
    assert.ok(isolatedAppData && freshSettings, "Windows filesystem QA requires fresh isolated settings.");
    const alternate = join(root, "second download folder");
    await mkdir(alternate);
    const results = [];
    for (let index = 0; index < 24; index++) {
      const folder = index % 2 === 0 ? alternate : output;
      try {
        assert.equal(await call("set_folder", { folder }), folder);
        assert.equal(JSON.parse(await readFile(settingsPath, "utf8")).folder, folder);
        results.push({ index, result: "committed" });
      } catch (error) {
        results.push({ index, result: String(error) });
      }
    }
    assert.ok(results.every(row => row.result === "committed"), JSON.stringify(results));
    const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
    async function withOpenSettings(action) {
      const program = "$f=[IO.File]::Open($env:XEN_LOCKED_SETTINGS,'Open','Read',7);"
        + "try{[Console]::WriteLine('ready');[Console]::Out.Flush();[void][Console]::ReadLine()}finally{$f.Dispose()}";
      const reader = spawn(shell, ["-NoProfile", "-EncodedCommand", Buffer.from(program, "utf16le").toString("base64")], {
        windowsHide: true, env: { ...portableEnv, XEN_LOCKED_SETTINGS: settingsPath },
        stdio: ["pipe", "pipe", "inherit"],
      });
      const exited = new Promise(resolve => reader.once("exit", resolve));
      try {
        const ready = await Promise.race([
          new Promise(resolve => reader.stdout.once("data", data => resolve(String(data).trim()))),
          exited, delay(8_000, "timeout", { ref: false }),
        ]);
        assert.equal(ready, "ready", "The fixture settings reader failed to start.");
        const release = () => { if (!reader.stdin.writableEnded) reader.stdin.end("\n"); };
        await action(release);
      } finally {
        if (!reader.stdin.writableEnded) reader.stdin.end("\n");
        await exited;
      }
    }
    if (process.env.XEN_TEST_SETTINGS_LOCK === "1") {
      const old = await readFile(settingsPath);
      await withOpenSettings(async () => {
        await assert.rejects(call("set_folder", { folder: alternate }), /Replace settings file:.*os error (5|32|33)/i);
        assert.deepEqual(await readFile(settingsPath), old);
        assert.equal((await call("snapshot")).folder, output);
      });
      await withOpenSettings(async release => {
        const released = setTimeout(release, 100);
        try {
          assert.equal(await call("set_folder", { folder: alternate }), alternate);
        } finally {
          clearTimeout(released);
        }
      });
      assert.equal(JSON.parse(await readFile(settingsPath, "utf8")).folder, alternate);
      assert.equal(await call("set_folder", { folder: output }), output);
      results.push({ locked: "write rejected without changing stored or in-memory state", transient: "committed after release" });
    }
    await writeFile(join(root, "settings-replacement-results.json"), JSON.stringify({
      pid: desktop.child.pid, fixtureRoot: root, results,
    }, null, 2));
    console.log("24 exact application settings replacements committed and matched their written values in " + root);
  }
  if (process.env.XEN_TEST_CREATOR_LAYOUT === "1") {
    assert.ok(freshSettings && isolatedAppData, "Layout checks require an isolated profile.");
    await desktop.evaluate("document.querySelector('[data-workspace=Studio]').click()");
    await waitFor("document.querySelector('[data-workspace=Studio]').getAttribute('aria-current') === 'page'");
    const layout = () => desktop.evaluate(`({
      width: innerWidth,
      height: innerHeight,
      available: screen.availWidth,
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      importHeight: document.querySelector('.studio-empty .primary').getBoundingClientRect().height,
      importVisible: Boolean(document.querySelector('.studio-empty .primary').offsetWidth),
      ratio: devicePixelRatio,
    })`);
    const normal = await layout();
    console.log("Ready for native maximize: " + root);
    await desktop.screenshot(join(root, "studio-normal.png"));
    await waitFor("innerWidth >= screen.availWidth - 12", 240_000);
    const maximized = await layout();
    await desktop.screenshot(join(root, "studio-maximized.png"));
    await desktop.evaluate("document.body.style.zoom = '125%'");
    const zoomed = await layout();
    assert.ok(zoomed.importVisible && zoomed.importHeight >= 40 && zoomed.overflow <= 1);
    await desktop.screenshot(join(root, "studio-maximized-125-percent-webview.png"));
    await desktop.evaluate("document.body.style.zoom = ''");
    await writeFile(join(root, "layout-results.json"), JSON.stringify({ normal, maximized, zoomed }, null, 2));
  } else if (process.env.XEN_TEST_PROMOTED_SMOKE === "1") {
    assert.ok(freshSettings && isolatedAppData, "The promoted smoke test uses an isolated fixture.");
    assert.equal(await analyze(source), "rabbit320");
    console.log("Promoted launcher loaded Download and analyzed the authorized HTTPS fixture.");
    await desktop.evaluate("document.querySelector('[data-workspace=Studio]').click()");
    await waitFor("document.querySelector('[data-workspace=Studio]').getAttribute('aria-current') === 'page'");
    await waitFor(button("Import video") + "?.disabled === false");
    assert.equal(await desktop.evaluate("document.querySelector('.shell-footer').textContent.includes('0.1.13')"), true);
    console.log("Promoted 0.1.13 launcher loaded Studio with Import video enabled.");
  } else if (process.env.XEN_TEST_STUDIO === "1") {
    assert.ok(freshSettings || readOnlyProfile, "Studio QA needs isolated downloader settings.");
    const runStudio = {
      Sequence: sequenceQa,
      Export: sequenceExportQa,
      Appearance: appearanceQa,
      Updater: updaterQa,
      InstalledFaults: installedFaultsQa,
      InstalledSmoke: async (ctx) => {
        const control = process.env.XEN_TEST_MISSION021B_PREVIEW_CONTROL === "1";
        assert.ok(productionInstalled || (control && freshSettings && isolatedAppData));
        if (!control) {
          console.log("Awaiting native Help > Check for Updates.");
          await waitFor("document.activeElement?.id === 'settings-updates-heading' && document.body.textContent.includes('A production update service is not configured')", 150_000);
          await desktop.screenshot(join(root, "installed-native-updates.png"));
        }
        await desktop.evaluate("document.querySelector('[data-workspace=Studio]').click()");
        await waitFor(button("Import video") + "?.disabled === false");
        await desktop.evaluate(button("Import video") + ".click()");
        const media = join(project, ".toolchain", "mission-018", "candidate", "mission-016-qa-1795451911256", "Audio.mkv");
        await announceDialog(ctx, "Import video", media);
        await waitFor("document.querySelector('video')?.readyState >= 2 && " + button("Play") + "?.disabled === false", 150_000, true);
        const playback = () => desktop.evaluate("({ time: document.querySelector('video').currentTime, muted: document.querySelector('video').muted, paused: document.querySelector('video').paused, error: document.querySelector('video').error?.code ?? null, ready: document.querySelector('video').readyState })");
        const initial = await playback();
        await desktop.evaluate(button("Play") + ".click()");
        let unmuted = await waitFor("document.querySelector('video')?.currentTime > 0.35 && !document.querySelector('video')?.muted", 13_000, true).then(() => true, () => false);
        const audioOn = await playback();
        let audioMuted, retried;
        if (!unmuted) {
          await desktop.evaluate(button("Mute") + ".click()");
          await waitFor("document.querySelector('video')?.currentTime > 0.35", 13_000, true);
          audioMuted = await playback();
          await desktop.evaluate(button("Unmute") + ".click()");
          unmuted = await waitFor("document.querySelector('video')?.currentTime > " + (audioMuted.time + 0.35), 13_000, true).then(() => true, () => false);
          retried = await playback();
        }
        await writeFile(join(root, "installed-playback.json"), JSON.stringify({unmuted,initial,audioOn,audioMuted,retried},null,2));
        assert.ok(unmuted, "Preview stalled with audio enabled in the current Windows audio environment.");
        console.log(control ? "Control preview advanced with audio enabled." : "Installed preview advanced with audio enabled. Native Help opened the honest production Updates screen.");
      },
      ProductionMigration: async ({ call, current, root }) => {
        assert.ok(productionInstalled);
        const before = JSON.parse(await readFile(settingsPath, "utf8"));
        const now = await call("snapshot");
        assert.deepEqual(now.history, before.history.map(item => ({size:null, ...item})));
        assert.equal(now.folder, before.folder);
        assert.match((await call("studio_snapshot")).workerDiagnostic, /AppContainer enabled/);
        const updates = await call("update_status");
        assert.equal(updates.installed, "0.1.19");
        assert.equal(updates.enabled, false);
        assert.equal(updates.channel, "Local release");
        assert.equal(updates.notes, null);
        assert.equal(updates.staged, false);
        assert.equal(updates.available, null);
        await assert.rejects(call("update_check"), /unavailable|not configured/i);
        await assert.rejects(call("update_install"), /unavailable|not configured/i);
        await current().screenshot(join(root, "production-installed-migration.png"));
        console.log("Copied owner settings and " + now.history.length + " history entries survived installed startup. AppContainer required and production updates disabled.");
      },
      Legacy: legacyProjectQa,
      Composition: compositionQa,
    }[process.env.XEN_TEST_MISSION021_MODE ?? process.env.XEN_TEST_MISSION020_MODE ?? process.env.XEN_TEST_MISSION019_MODE] ?? (process.env.XEN_TEST_COMPOSITION === "1" ? compositionQa : studioQa);
    await runStudio({
      root, output, exe, project, source, portableEnv, launch, button, call, waitFor, updateInput,
      evaluate: expression => desktop.evaluate(expression),
      current: () => desktop,
      replace: value => { desktop = value; },
    });
  } else {
  await assert.rejects(analyze(origin + "/slow/xen.mpd"), /https|public|blocked/i);
  assert.deepEqual(await readdir(output), []);
  console.log("The portable build rejected local HTTP in the desktop UI.");

  assert.equal(await analyze(source), "rabbit320");

  if (process.env.XEN_TEST_QUEUE !== "1" && process.env.XEN_TEST_AUDIO !== "1" && process.env.XEN_TEST_MISSION006 !== "1" && process.env.XEN_TEST_ACTIVE_CLOSE !== "1") {
    const missing = join(root, "folder deleted after selection");
    await assert.rejects(call("set_folder", { folder: missing }), /existing download folder/i);
    await mkdir(missing);
    assert.equal(await call("set_folder", { folder: missing }), missing);
    await desktop.evaluate("location.reload()");
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + encoded(missing));
    assert.equal(await analyze(source), "rabbit320");
    await rmdir(missing);
    await desktop.evaluate(button("Download video") + ".click()");
    await assert.rejects(waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'"),
      /download folder/i);
    console.log("Missing and removed destinations failed safely.");

    const denied = join(root, "read-only folder");
    await mkdir(denied);
    const whoami = spawnSync("whoami.exe", ["/user", "/fo", "csv", "/nh"], {
      env: portableEnv, encoding: "utf8", windowsHide: true,
    });
    assert.equal(whoami.status, 0, whoami.stderr);
    const sid = whoami.stdout.match(/S-1-(?:\d+-)*\d+/)?.[0];
    assert.ok(sid);
    const acl = (args) => spawnSync("icacls.exe", [denied, ...args], {
      env: portableEnv, encoding: "utf8", windowsHide: true,
    });
    const deny = acl(["/deny", "*" + sid + ":(WD,AD)"]);
    assert.equal(deny.status, 0, deny.stderr);
    try {
      assert.equal(await call("set_folder", { folder: denied }), denied);
    await desktop.evaluate("location.reload()");
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + encoded(denied));
      assert.equal(await analyze(source), "rabbit320");
      await desktop.evaluate(button("Download video") + ".click()");
      await assert.rejects(waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'"),
        /denied access|temporary download/i);
      assert.deepEqual(await readdir(denied), []);
    } finally {
      const restore = acl(["/remove:d", "*" + sid]);
      assert.equal(restore.status, 0, restore.stderr);
    }
    assert.equal(await call("set_folder", { folder: output }), output);
    await desktop.evaluate("location.reload()");
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + encoded(output));
    assert.equal(await analyze(source), "rabbit320");
    console.log("The read-only ACL destination rejected writing and left no staged output.");
  }

  await desktop.evaluate(button("Download video") + ".click()");
  await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'");
  const entry = (await call("snapshot")).history[0];
  assert.equal(entry.title, "rabbit320");
  assert.equal(entry.container, "mp4");
  assert.equal(entry.duration, 7.8);
  assert.equal((await stat(entry.path)).size, 834563);
  assert.equal(createHash("sha256").update(await readFile(entry.path)).digest("hex"),
    "d0502ba7824940e90424847cd6094c858bab778703e382a0fbb71db533e4ad30");
  const probe = spawnSync(join(dirname(exe), "tools", "ffprobe.exe"), [
    "-v", "error", "-count_packets", "-show_entries", "stream=codec_type,codec_name,nb_read_packets", "-of", "json", entry.path,
  ], { encoding: "utf8" });
  assert.equal(probe.status, 0);
  const streams = JSON.parse(probe.stdout).streams;
  assert.ok(streams.some((stream) => stream.codec_name === "h264" && stream.nb_read_packets === "234"));
  assert.ok(streams.some((stream) => stream.codec_name === "aac" && stream.nb_read_packets === "335"));
  assert.match(entry.path.split(/[\\/]/).at(-1), /^XEN-rabbit320-[a-f0-9]{12}\.mp4$/);
  const decode = spawnSync(join(dirname(exe), "tools", "ffmpeg.exe"), [
    "-v", "error", "-xerror", "-i", entry.path, "-map", "0:v:0", "-map", "0:a:0", "-f", "null", "-",
  ], { encoding: "utf8" });
  assert.equal(decode.status, 0, decode.stderr);
  console.log("Public HTTPS redirect, named output, exact bytes, 7.8s duration and full video/audio decode passed.");
  console.log("Playback sample: " + entry.path);


  const duplicate = spawn(exe, [], { cwd: dirname(exe), stdio: "ignore", env: portableEnv });
  const duplicateExit = await Promise.race([
    new Promise((done, reject) => { duplicate.once("exit", done); duplicate.once("error", reject); }),
    delay(6000, "still running", { ref: false }),
  ]);
  if (duplicateExit === "still running") duplicate.kill();
  assert.equal(duplicateExit, 0, "Second instance should exit without opening shared state.");
  assert.equal((await call("snapshot")).history[0].id, entry.id);
  console.log("Duplicate launch handed off to the existing instance.");

  const originalPid = desktop.child.pid;
  await desktop.close(true);
  desktop = await launch();
  assert.notEqual(desktop.child.pid, originalPid);
  await waitFor("document.querySelector('.entry-info strong')?.textContent === 'rabbit320'");
  assert.equal((await call("snapshot")).history[0].id, entry.id);
  assert.equal((await call("snapshot")).folder, output);
  console.log("Process restart loaded the saved destination and verified history.");
  if (productionInstalled) {
    const before = (await call("snapshot")).history;
    await analyze(source);
    await desktop.evaluate(button("Download video") + ".click()");
    await waitFor(button("Cancel") + "?.disabled === false", 5000);
    await desktop.evaluate(button("Cancel") + ".click()");
    await waitFor("document.body.innerText.includes('Download cancelled.') || Boolean(document.querySelector('.job[data-phase=Cancelled]'))", 25_000, true);
    assert.deepEqual((await call("snapshot")).history, before);
    assert.ok(!(await readdir(output)).some(name => name.startsWith(".xen-job-")));
    console.log("Installed Download exposed active progress, cancelled, cleared staging, and preserved history.");
  }
  if (process.env.XEN_TEST_MISSION006 === "1") {
    assert.ok(freshSettings, "Mission 006 QA needs isolated app settings.");
    await mission006({
      root, output, exe, project, source, portableEnv, launch, button, call, waitFor, updateInput,
      evaluate: expression => desktop.evaluate(expression),
      current: () => desktop,
      replace: value => { desktop = value; },
      crash: async instance => {
        const exited = new Promise(resolve => instance.child.once("exit", resolve));
        assert.ok(instance.child.kill(), "Could not terminate the test process.");
        await exited;
      },
    });
  }

  if (process.env.XEN_TEST_CORE_ONLY !== "1") {
    try {
      const title = await analyze("https://www.youtube.com/watch?v=aqz-KE-bpKQ");
      assert.match(title, /Big Buck Bunny/);
      await waitFor("document.querySelector('.thumbnail img')?.naturalWidth > 0", 25_000);
      await waitFor("Array.from(document.querySelector('#resolution').options).some(option => option.value === '1080')");
      console.log("YouTube title, resolution menu and decoded thumbnail passed in the desktop WebView.");
      const screenshot = join(root, "desktop-metadata.png");
      await desktop.screenshot(screenshot);
      console.log("Rendered WebView snapshot: " + screenshot);
    } catch (error) {
      console.log("Hosted desktop thumbnail check incomplete: " + error.message);
    }
    try {
      const title = await analyze("https://www.youtube.com/shorts/M_zFESTGbrs");
      assert.match(title, /singularity/i);
      await desktop.evaluate("document.querySelector('input[name=mode][value=mp4]').click()");
      await desktop.evaluate(button("Download video") + ".click()");
      await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'", 85_000);
      const short = (await call("snapshot")).history[0];
      assert.equal(short.title, title);
      assert.equal(short.container, "mp4");
      assert.ok(short.duration > 20 && short.duration < 22);
      const verified = spawnSync(join(dirname(exe), "tools", "ffprobe.exe"), [
        "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=codec_name,height",
        "-of", "default=nw=1", short.path,
      ], { encoding: "utf8" });
      assert.equal(verified.status, 0);
      console.log("Packaged app downloaded and verified the Blender Studio Short. " + verified.stdout.trim().replace(/\s+/g, " "));
    } catch (error) {
      console.log("Packaged app Short check incomplete: " + error.message);
    }
    try {
      const title = await analyze("https://x.com/USGSVolcanoes/status/1600252502217211904");
      assert.match(title, /fissure 3/i);
      await waitFor("Array.from(document.querySelector('#resolution').options).some(option => option.value === '720')");
      await updateInput("#resolution", "720", "HTMLSelectElement", "change");
      await desktop.evaluate("document.querySelector('input[name=mode][value=mp4]').click()");
      await desktop.evaluate(button("Download video") + ".click()");
      await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'", 85_000);
      const native = (await call("snapshot")).history[0];
      assert.equal(native.title, title);
      assert.equal(native.container, "mp4");
      assert.ok(native.duration > 9 && native.duration < 11);
      const probe = spawnSync(join(dirname(exe), "tools", "ffprobe.exe"), [
        "-v", "error", "-count_packets", "-show_entries", "stream=codec_name,codec_type,height,nb_read_packets",
        "-of", "json", native.path,
      ], { encoding: "utf8" });
      assert.equal(probe.status, 0);
      const streams = JSON.parse(probe.stdout).streams;
      assert.ok(streams.some(stream => stream.codec_name === "h264" && stream.height === 720 && Number(stream.nb_read_packets) > 0));
      assert.ok(streams.some(stream => stream.codec_name === "aac" && Number(stream.nb_read_packets) > 0));
      console.log("Packaged app downloaded and verified native USGS X video at 720p with AAC audio.");
    } catch (error) {
      console.log("Packaged app native X check incomplete: " + error.message);
    }
    const fixtures = [
      ["Facebook video", "https://www.facebook.com/USGSVolcanoes/videos/2047215991973618/", /USGS|lava|drone|K.lauea/i, null],
      ["Facebook Reel", "https://www.facebook.com/reel/1056346190744779/", /Menon|NASA/i, null],
      ["Instagram Reel", "https://www.instagram.com/reel/DeTUk4sDSp-/", /NASA/i, null],
      ["YouTube", "https://www.youtube.com/watch?v=aqz-KE-bpKQ", /Big Buck Bunny/i, "360"],
    ];
    for (const [platform, url, expectedTitle, resolution] of fixtures) {
      if (platform === "Instagram Reel" && process.env.XEN_TEST_SKIP_INSTAGRAM === "1") {
        console.log("Instagram Reel replay skipped after the anonymous rate-limit response.");
        continue;
      }
      try {
        const title = await analyze(url);
        assert.match(title, expectedTitle);
        assert.ok(await desktop.evaluate("document.querySelectorAll('#resolution option').length > 1"));
        await desktop.evaluate("document.querySelector('input[name=mode][value=mp4]').click()");
        if (resolution) await updateInput("#resolution", resolution, "HTMLSelectElement", "change");
        await desktop.evaluate(button("Download video") + ".click()");
        await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'", 110_000);
        const entry = (await call("snapshot")).history[0];
        assert.equal(entry.title, title);
        assert.equal(entry.container, "mp4");
        const { video, audio } = probeMedia(entry.path);
        assert.ok(video && audio);
        if (resolution) assert.equal(video.height, Number(resolution));
        console.log(platform + " verified from the portable app: " +
          JSON.stringify({ title, duration: entry.duration, video, audio }));
      } catch (error) {
        console.log(platform + " portable check incomplete: " + error.message);
      }
    }
  }



  if (process.env.XEN_TEST_AUDIO === "1") {
    const title = await analyze("https://www.youtube.com/watch?v=aqz-KE-bpKQ");
    assert.match(title, /Big Buck Bunny/i);
    await waitFor("document.querySelector('.thumbnail img')?.naturalWidth > 0");
    await waitFor("document.querySelectorAll('#resolution option').length > 1");
    await waitFor("document.querySelector('input[name=mode][value=m4a]') !== null");
    await desktop.screenshot(join(root, "available-formats.png"));
    await desktop.evaluate("document.querySelector('input[name=mode][value=m4a]').click()");
    assert.equal(await desktop.evaluate("document.querySelector('#resolution').disabled"), true);
    await desktop.evaluate(button("Download audio") + ".click()");
    await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'", 110000);
    const audio = (await call("snapshot")).history[0];
    const tracks = probeMedia(audio.path);
    assert.equal(audio.container, "m4a");
    assert.equal(tracks.video, undefined);
    assert.equal(tracks.audio?.codec_name, "aac");
    assert.ok(audio.duration > 630 && audio.duration < 640);
    assert.equal((await stat(audio.path)).size, audio.size);
    console.log("Live M4A source stream verified as AAC audio only, " + audio.duration + " seconds, " + audio.size + " bytes.");
  }

  if (process.env.XEN_TEST_QUEUE === "1") {
    assert.ok(freshSettings, "Queue QA clears only the isolated test history.");
    const direct = "https://raw.githubusercontent.com/mdn/learning-area/refs/heads/main/accessibility/multimedia/rabbit320.mp4";
    const blocked = "https://127.0.0.1/queue-fixture";
    const jobCount = phase => "document.querySelectorAll('.job[data-phase=" + phase + "]').length";
    const click = async name => desktop.evaluate(button(name) + ".click()");
    const pasteBatch = async links => updateInput("#batch", links.join("\n"), "HTMLTextAreaElement", "input");
    const historyCount = async () => (await call("snapshot")).history.length;
    assert.equal(await historyCount(), 1);

    await click("Batch links");
    await pasteBatch(Array.from({ length: 11 }, (_, index) => "https://fixture.example/" + index));
    await click("Add to queue");
    await waitFor(button("Confirm batch") + " !== undefined");
    assert.equal(await desktop.evaluate(jobCount("Queued")), 0);
    await click("Back");

    await pasteBatch([source, direct, blocked, source + "#duplicate", "http://example.test/invalid"]);
    await click("Add to queue");
    await waitFor(jobCount("Queued") + " === 3");
    await waitFor("document.querySelector('.inline-note')?.textContent?.includes('1 duplicate')");
    await desktop.screenshot(join(root, "batch-queue.png"));
    assert.equal(await historyCount(), 1);
    await click("Start / resume");
    await waitFor(jobCount("Analyzing") + " === 1");
    assert.equal(await desktop.evaluate("document.querySelector('.job[data-phase=Analyzing] strong')?.title"), source);
    await click("Pause queue");
    await waitFor("document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.' && " + jobCount("Queued") + " === 2");
    assert.equal(await historyCount(), 2);
    assert.equal(await desktop.evaluate(jobCount("Queued")), 2);

    await click("Cancel queued");
    await waitFor(jobCount("Cancelled") + " === 1");
    await click("Retry");
    await waitFor(jobCount("Queued") + " === 2");
    assert.equal(await desktop.evaluate("document.querySelector('.job[data-phase=Queued] strong')?.title"), blocked);
    await click("Start / resume");
    await waitFor(jobCount("Failed") + " === 1");
    assert.match(await desktop.evaluate("document.querySelector('.job-error')?.textContent"), /blocked|public HTTPS/i);
    await waitFor(jobCount("Queued") + " === 0 && document.querySelector('main[aria-labelledby=download-heading] .notice')?.textContent === 'Download verified and saved.'");
    await waitFor(button("Pause queue") + " === undefined");
    const verified = (await call("snapshot")).history;
    assert.equal(verified.length, 3);
    assert.ok(verified.slice(0, 2).every(item => item.size === 834563 && item.container === "mp4"));
    assert.notEqual(verified[0].path, verified[1].path);
    console.log("FIFO, pause between jobs, resume, pending cancel, retry-at-tail, and a blocked failing item passed in the extracted app.");

    await click("Retry");
    await waitFor(jobCount("Queued") + " === 1");
    await click("Remove");
    await waitFor("document.querySelectorAll('.job').length === 0");

    await pasteBatch([source]);
    await click("Add to queue");
    await waitFor(jobCount("Queued") + " === 1");
    await click("Start / resume");
    await waitFor(jobCount("Analyzing") + " === 1");
    await click("Cancel");
    await waitFor(jobCount("Cancelled") + " === 1");
    assert.equal(await historyCount(), 3);
    assert.ok(!(await readdir(output)).some(name => name.startsWith(".xen-")));
    console.log("Native cancellation stopped the active queued item without adding completed history or leaving staging.");

    await click("Single link");
    const optIn = "Array.from(document.querySelectorAll('label')).find(label => label.textContent?.includes('Clipboard shortcut')).querySelector('input')";
    assert.equal(await desktop.evaluate(button("Paste link(s)") + " === undefined"), true);
    await desktop.evaluate(optIn + ".click()");
    await waitFor(button("Paste link(s)") + " !== undefined");
    assert.equal(await desktop.evaluate("document.querySelector('#url').value"), "");
    await desktop.evaluate(optIn + ".click()");
    await waitFor(button("Paste link(s)") + " === undefined");
    console.log("Clipboard opt-in and disable UI passed without inspecting the user's clipboard.");

    await analyze(source);
    await desktop.screenshot(join(root, "single-download.png"));
    await desktop.viewport(580, 760);
    await waitFor("window.innerWidth === 580");
    assert.ok(await desktop.evaluate("document.documentElement.scrollWidth <= window.innerWidth"));
    await desktop.screenshot(join(root, "narrow-download.png"));
    await desktop.viewport();
    console.log("The 580px desktop WebView layout fit without horizontal overflow.");
    const shell = join(portableEnv.SystemRoot, "System32", "WindowsPowerShell", "v1.0", "powershell.exe");
    const timing = spawnSync(shell, [
      "-NoProfile", "-NonInteractive", "-Command",
      "$p=Get-Process -Id " + desktop.child.pid + "; $a=$p.CPU; Start-Sleep -Seconds 4; $p.Refresh(); " +
      "'Idle native host: CPU seconds=' + [math]::Round(($p.CPU-$a),3) + ', working set MiB=' + [math]::Round(($p.WorkingSet64/1MB),1)",
    ], { encoding: "utf8", windowsHide: true, timeout: 10000 });
    if (timing.status === 0) console.log(timing.stdout.trim());

    await call("open_download", { id: verified[0].id, reveal: false });
    await call("open_download", { id: verified[0].id, reveal: true });
    console.log("Windows accepted Open file and Show in folder for a queued download.");
    await click("Clear completed history");
    await waitFor(button("Clear history") + " !== undefined");
    assert.equal(await historyCount(), 3);
    await click("Clear history");
    await waitFor("document.querySelector('.history .empty') !== null");
    for (const item of verified) assert.ok((await stat(item.path)).isFile());
    await desktop.close(true);
    desktop = await launch();
    await waitFor("document.querySelector('.history .empty') !== null");
    assert.equal(await historyCount(), 0);
    console.log("Confirmed history clearing survived restart and preserved all completed files.");
  }

  if (process.env.XEN_TEST_ACTIVE_CLOSE === "1") {
    const film = process.env.XEN_TEST_CLOSE_URL || "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    const mediaTitle = await analyze(film);
    if (!process.env.XEN_TEST_CLOSE_URL) assert.match(mediaTitle, /Big Buck Bunny/i);
    const beforeShutdown = (await call("snapshot")).history.map(item => item.id);
    await desktop.evaluate("document.querySelector('input[name=mode][value=mp4]').click()");
    if (!process.env.XEN_TEST_CLOSE_URL) await updateInput("#resolution", "360", "HTMLSelectElement", "change");
    await desktop.evaluate(button("Download video") + ".click()");
    const ready = Date.now() + 15000;
    while (!(await readdir(output)).some(name => name.startsWith(".xen-job-"))) {
      if (Date.now() >= ready) throw Error("Expected an active staging directory before shutdown.");
      const error = await desktop.evaluate("document.querySelector('main[aria-labelledby=download-heading] [role=alert]')?.textContent");
      if (error) throw Error(error);
      await delay(50);
    }
    await desktop.close(true, "during Download");
    assert.ok(!(await readdir(output)).some(name => name.startsWith(".xen-job-")), "Staging remained after closing XEN.");
    desktop = await launch();
    await waitFor("document.querySelector('.folder-text span')?.getAttribute('title') === " + encoded(output));
    assert.deepEqual((await call("snapshot")).history.map(item => item.id), beforeShutdown);
    console.log("Closing during a public download cancelled native work, removed staging, and preserved history.");
  }

  await call("set_folder", { folder: previousFolder });
  previousFolder = undefined;
  console.log("Restored the previously selected download destination.");
  if (process.env.XEN_TEST_SHELL === "1") {
    for (const reveal of [false, true]) {
      try {
        const command = "window.__TAURI_INTERNALS__.invoke('open_download'," + encoded({ id: entry.id, reveal }) + ")";
        await desktop.evaluate("delete window.shellResult; void " + command +
          ".then(() => window.shellResult='accepted', (error) => window.shellResult=String(error))");
        assert.ok((await call("snapshot")).history.some(item => item.id === entry.id));
        const deadline = Date.now() + 10000;
        let result;
        while (Date.now() < deadline && !result) {
          result = await desktop.evaluate("window.shellResult");
          if (!result) await delay(250);
        }
        console.log((reveal ? "Show in folder" : "Open file") + ": " +
          (result || "awaiting Windows interaction") + ". XEN remained responsive.");
      } catch (error) {
        console.log((reveal ? "Show in folder" : "Open file") + " failed: " + error.message);
      }
    }
  }
  }
  }
} finally {
  try {
    if (desktop && previousFolder && !restoreSettings) {
      await call("set_folder", { folder: previousFolder });
    }
  } finally {
    await desktop?.close();
    if (restoreSettings) {
      await rm(settingsPath, { force: true });
      if (savedSettings) await rename(settingsBackup, settingsPath);
      console.log("Restored the original settings file after desktop QA.");
    }
  }
}
