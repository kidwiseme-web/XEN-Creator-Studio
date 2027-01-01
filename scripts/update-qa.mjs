import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

export async function updaterQa(ctx) {
  const {root, evaluate, button, call, waitFor, current} = ctx;
  const setup = process.env.XEN_PILOT_NEXT_SETUP;
  assert.ok(setup, "Provide the signed 0.1.18 pilot setup.");
  const packageBytes = await readFile(setup);
  const signature = (await readFile(setup + ".sig", "utf8")).trim();
  assert.ok(signature.length > 50);
  const target = "windows-aarch64-nsis";
  const url = "http://127.0.0.1:48721/setup.exe";
  const cases = [];
  let mode = "none";
  function manifest() {
    return {
      version: mode === "wrong-version" ? "0.1.19" : mode === "older-release" ? "0.1.16" : "0.1.18",
      notes: "Mission 021 signed Windows ARM64 development update.",
      platforms: {
        [mode === "wrong-arch" ? "windows-x86_64-nsis" : target]: {
          url: mode === "different-host" ? "http://127.0.0.2:48721/setup.exe" : url,
          signature: mode === "bad-signature" ? "invalid-signature" : signature,
        },
      },
    };
  }
  const server = createServer((req, res) => {
    if (req.url === "/manifest.json" && mode === "none") {
      res.writeHead(204).end();
    } else if (req.url === "/manifest.json") {
      const body = Buffer.from(mode === "bad-json" ? "{" : JSON.stringify(manifest()));
      res.writeHead(200, { "Content-Type": "application/json", "Content-Length": body.length }).end(body);
    } else if (req.url === "/setup.exe") {
      res.writeHead(200, { "Content-Type": "application/octet-stream", "Content-Length": packageBytes.length });
      if (mode === "interrupted") {
        res.write(packageBytes.subarray(0, 8192), () => setTimeout(() => res.destroy(), 60));
      } else if (mode === "modified") {
        const head = Buffer.from(packageBytes.subarray(0, 4096));
        head[1024] ^= 1;
        res.write(head);
        res.end(packageBytes.subarray(4096));
      } else res.end(packageBytes);
    } else {
      res.writeHead(404).end();
    }
  });
  const status = () => call("update_status");
  const check = () => call("update_check");
  const dl = async () => {
    const channel = await evaluate("window.__TAURI_INTERNALS__.transformCallback(() => {})");
    return call("update_download", {progress:"__CHANNEL__:" + channel});
  };
  assert.equal((await status()).installed, "0.1.17");
  const history = (await call("snapshot")).history;
  assert.ok(history.some(entry => entry.title === "Migration history fixture"));
  assert.equal((await status()).enabled, true);
  assert.match((await call("studio_snapshot")).workerDiagnostic, /AppContainer enabled/);
  await current().screenshot(join(root, "installed-pilot-home.png"));
  await assert.rejects(check, /unreachable/);
  cases.push("unreachable rejected");
  await new Promise((done, reject) => {
    server.once("error", reject);
    server.listen(48721, "127.0.0.1", done);
  });
  try {
    assert.equal((await check()).available, null);
    cases.push("HTTP 204 means no update");
    mode = "older-release";
    assert.equal((await check()).available, null);
    cases.push("older release ignored");
    for (const [failure, expected] of [
      ["wrong-arch", /No Windows ARM64/], ["bad-json", /Invalid update metadata/], ["different-host", /outside the local/],
    ]) {
      mode = failure;
      await assert.rejects(check, expected);
      assert.equal((await status()).staged, false);
      cases.push(failure + " rejected");
    }
    for (const [failure, expected] of [
      ["bad-signature", /signature verification failed/], ["modified", /signature verification failed/],
      ["wrong-version", /signature verification failed/], ["interrupted", /interrupted|all bytes/],
    ]) {
      mode = failure;
      assert.ok((await check()).available);
      await assert.rejects(dl, expected);
      assert.equal((await status()).staged, false);
      cases.push(failure + " rejected");
    }
    mode = "valid";
    await evaluate("document.querySelector('[data-workspace=Settings]').click()");
    await waitFor(button("Check for updates") + "?.disabled === false");
    await evaluate(button("Check for updates") + ".click()");
    await waitFor(button("Download and verify") + "?.disabled === false");
    await evaluate(button("Download and verify") + ".click()");
    await waitFor(button("Install and restart") + "?.disabled === false", 120_000);
    assert.equal((await status()).available, "0.1.18");
    assert.equal((await status()).staged, true);
    await current().screenshot(join(root, "verified-pilot-update.png"));
    await evaluate(button("Install and restart") + ".click()");
    assert.equal(await evaluate(button("Confirm restart") + "?.disabled === false"), true);
    await evaluate(button("Keep working") + ".click()");
    assert.equal((await status()).installed, "0.1.17");
    cases.push("signed newer package verified, restart refusal preserved current version");
    await writeFile(join(root, "update-results.json"), JSON.stringify({cases, migrationHistoryCount: history.length, packageSize:packageBytes.length}, null, 2));
    console.log("Update pilot checked " + root + " " + JSON.stringify(cases));
    if (process.env.XEN_PILOT_APPLY === "1") {
      const child = current().child;
      const exited = new Promise(resolve => child.once("exit", resolve));
      await evaluate(button("Install and restart") + ".click()");
      await evaluate(button("Confirm restart") + ".click()").catch(() => {});
      await Promise.race([exited, new Promise((_, reject) => setTimeout(() => reject(Error("The update did not launch.")), 25_000).unref())]);
      console.log("The verified updater launched setup and exited the running 0.1.17 pilot.");
    }
  } finally {
    server.closeAllConnections();
    await new Promise(done => server.close(done));
  }
}

export async function installedFaultsQa({ call, current, root }) {
  const snapshot = await call("snapshot");
  assert.match(snapshot.warning, /Local settings could not be read/);
  assert.deepEqual(snapshot.history, []);
  assert.match((await call("studio_snapshot")).workerDiagnostic, /AppContainer enabled/);
  await assert.rejects(call("analyze", { url: "https://example.com/xen-qa-fixture.mp4" }), /Media tools are missing/);
  await current().screenshot(join(root, "installed-recovery-warning.png"));
  console.log("The installed pilot retained startup access with incompatible settings and refused analysis with a missing bundled tool.");
}
