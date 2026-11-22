import { spawn, spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, extname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const root = resolve(import.meta.dirname, "..");
const fixture = await mkdtemp(join(tmpdir(), "xen-fixture-"));
const live = process.argv.includes("--live");
const publicUrl = "https://raw.githubusercontent.com/mdn/learning-area/master/accessibility/multimedia/rabbit320.mp4";

const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const name = basename(path);
  if (path === "/unsupported") {
    response.writeHead(200, { "Content-Type": "text/html" }).end("<html>No media here</html>");
    return;
  }
  try {
    if (path.startsWith("/missing-fragment/") && name === "chunk-stream0-00002.m4s") {
      response.writeHead(404).end();
      return;
    }
    if (!/^(xen\.mpd|init-[\w-]+\.m4s|chunk-[\w-]+\.m4s|combined\.mp4|silent\.mp4|audio\.m4a|broken\.mp4|unknown-codec\.mp4)$/.test(name)) {
      response.writeHead(404).end();
      return;
    }
    const data = await readFile(join(fixture, name));
    const mime = { ".mpd": "application/dash+xml", ".m4s": "video/mp4", ".mp4": "video/mp4", ".m4a": "audio/mp4" };
    response.writeHead(200, { "Content-Type": mime[extname(name)], "Content-Length": data.length });
    if (request.method === "HEAD") {
      response.end();
    } else if (path.startsWith("/interrupted/")) {
      response.write(data.subarray(0, Math.ceil(data.length / 3)));
      await delay(50);
      response.destroy();
    } else if (path.startsWith("/slow/") && name.startsWith("chunk-")) {
      for (let offset = 0; offset < data.length && !response.destroyed; offset += 1024) {
        response.write(data.subarray(offset, offset + 1024));
        await delay(150);
      }
      response.end();
    } else {
      response.end(data);
    }
  } catch {
    response.end();
  }
});

try {
  const ffmpeg = (args) => {
    const result = spawnSync(join(root, "tools", "ffmpeg.exe"), ["-v", "error", ...args], { cwd: fixture, stdio: "inherit" });
    if (result.status !== 0) throw new Error("Could not generate an integration fixture.", { cause: result.error });
  };
  ffmpeg([
    "-f", "lavfi", "-i", "testsrc2=size=320x180:rate=24",
    "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=44100",
    "-f", "lavfi", "-i", "color=c=blue:size=1920x1080:rate=24", "-t", "4",
    "-map", "0:v", "-map", "2:v", "-map", "1:a", "-c:v", "libx264", "-threads:v", "2",
    "-pix_fmt", "yuv420p", "-preset", "ultrafast", "-g", "24", "-c:a", "aac",
    "-f", "dash", "-seg_duration", "1", "-adaptation_sets", "id=0,streams=v id=1,streams=a",
    "xen.mpd",
  ]);
  ffmpeg(["-f", "lavfi", "-i", "testsrc2=size=320x180:rate=24", "-f", "lavfi", "-i",
    "sine=frequency=440:sample_rate=44100", "-t", "3", "-c:v", "libx264", "-threads:v", "2",
    "-preset", "ultrafast", "-c:a", "aac", "-movflags", "+faststart", "combined.mp4"]);
  ffmpeg(["-i", "combined.mp4", "-an", "-c:v", "copy", "silent.mp4"]);
  ffmpeg(["-i", "combined.mp4", "-vn", "-c:a", "copy", "audio.m4a"]);
  await writeFile(join(fixture, "broken.mp4"), "This fixture is not a readable media container.");
  const unknownCodec = await readFile(join(fixture, "combined.mp4"));
  const sampleDescription = unknownCodec.indexOf("stsd");
  if (sampleDescription < 0 || unknownCodec.toString("ascii", sampleDescription + 16, sampleDescription + 20) !== "avc1") {
    throw new Error("Expected an H.264 video sample description in the generated fixture.");
  }
  unknownCodec.write("zzzz", sampleDescription + 16, "ascii");
  await writeFile(join(fixture, "unknown-codec.mp4"), unknownCodec);
  const files = await readdir(fixture);
  if (!files.some((name) => name.startsWith("chunk-stream0-")) || !files.some((name) => name.startsWith("chunk-stream2-"))) {
    throw new Error("FFmpeg did not create both fixture tracks.");
  }
  console.log("Generated real DASH with separate H.264 and AAC tracks (" + files.length + " files).");
  await new Promise((onListening, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", onListening);
  });
  const origin = "http://127.0.0.1:" + server.address().port;
  if (process.argv.includes("--compare-baseline")) {
    for (const policy of ["--skip-unavailable-fragments", "--abort-on-unavailable-fragments"]) {
      const result = await new Promise((done, reject) => {
        const tool = spawn(join(root, "tools", "yt-dlp.exe"), [
          "--ignore-config", "--no-plugin-dirs", "--no-cache-dir", "--no-remote-components",
          "--ffmpeg-location", join(root, "tools"), "--fragment-retries", "0", policy,
          "--no-progress", "--format", "bv[height=180]+ba", "--output", join(fixture, policy.slice(2) + ".%(ext)s"),
          "--", origin + "/missing-fragment/xen.mpd",
        ], { stdio: "inherit" });
        tool.once("error", reject);
        tool.once("exit", done);
      });
      console.log(policy + " exit code: " + result);
    }
  }
  const env = { ...process.env, XEN_TEST_ORIGIN: origin, XEN_TEST_PUBLIC_URL: live ? publicUrl : "" };
  const desktop = process.argv.includes("--desktop");
  const testArgs = desktop ? ["scripts/desktop-qa.mjs"] : [
    "test", "--locked", "--manifest-path", "src-tauri/Cargo.toml", "--target", "aarch64-pc-windows-msvc",
    "integration_", "--", "--ignored", "--nocapture", "--test-threads=1",
    ...(live ? [] : ["--skip", "integration_public"]),
  ];
  process.exitCode = await new Promise((onExit, reject) => {
    const test = spawn(desktop ? "node.exe" : "cargo.exe", testArgs, { cwd: root, env, stdio: "inherit" });
    test.once("error", reject);
    test.once("exit", (code) => onExit(code ?? 1));
  });
} finally {
  server.closeAllConnections();
  server.close();
  await rm(fixture, { recursive: true, force: true });
}
