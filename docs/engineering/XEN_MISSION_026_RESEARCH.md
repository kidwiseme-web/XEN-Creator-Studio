# Mission 026 research and integration eligibility

Reviewed 2026-11-26. The inspected project records and recent and historical Codex summaries did not identify a matching active Lemo investigation or a completed local report. This phase independently reviewed the pinned release and current upstream materials. It made no changes to another task.

## Lemo Opuscar

The research pin is release 2.0.0 at commit `2ef41cca9a9330c96c00ec0d8d40807b4b062bb4`. Upstream's current branch has moved ahead of that tag. The tagged toolkit separates time-directed scene and camera rendering, audio layers and encoding. Its Node package declares Playwright Core and Three.js dependencies. The useful design concept is frame-time evaluation from one composition clock. Browser capture, downloaded voices and samples, multiprocessing and 3D all expand the footprint, and no ARM64 portability result for this upstream stack was established locally. The original XEN experiment tests frame-time and audio scheduling using converted frame data and the currently pinned FFmpeg. [Release pin](https://github.com/lemomo-ai/lemo-opuscar/commit/2ef41cca9a9330c96c00ec0d8d40807b4b062bb4) · [Tagged technique guide](https://raw.githubusercontent.com/lemomo-ai/lemo-opuscar/v2.0.0/TECHNIQUE.md) · [Tagged package](https://github.com/lemomo-ai/lemo-opuscar/blob/v2.0.0/package.json)

| Path or artifact | Eligibility decision |
| --- | --- |
| `core/render/*`, `tools/*`, `styleboard/*`, plugin code | Potential MIT portions require a per-file and transitive audit. No files imported. |
| `plugin/skills/lemo-opuscar/scripts/setup.sh` | Research only. Managed sparse clones can fetch and hard-reset to upstream main, and dependency modes install browser, Node and Python tiers. No execution or adoption. |
| `*.md`, style instructions and listed prompts | CC BY-NC 4.0 applies in the pinned license. Separate film-production permission has a narrower purpose than incorporation into a commercial product. Exclude from XEN. |
| `styles/*/*.srt`, posters, stills and demo videos | Upstream-owned portions generally use CC BY 4.0 with exceptions. Exclude by default. |
| Depicted characters, third-party UI, marks, six excluded voice tracks and external assets | Independent terms and exceptions. Exclude. |
| Fonts, music libraries, photographs, datasets and models | Verify each original provider, asset, attribution and distribution license before any future proposal. Exclude in this increment. |

The pinned LICENSE controls the review. The available REUSE metadata provides additional path mappings and exceptions. The scripts were read as inert source. Commercial film permission and general distribution of style materials have separate terms. No external repository code, install scripts, prompts, assets or dependencies were adopted. [Pinned license](https://raw.githubusercontent.com/lemomo-ai/lemo-opuscar/2ef41cca9a9330c96c00ec0d8d40807b4b062bb4/LICENSE) · [Current path metadata](https://raw.githubusercontent.com/lemomo-ai/lemo-opuscar/main/REUSE.toml) · [Tagged setup script](https://raw.githubusercontent.com/lemomo-ai/lemo-opuscar/v2.0.0/plugin/skills/lemo-opuscar/scripts/setup.sh)

## Technology comparison

These are relative architectural estimates, with locally measured ARM64 support limited to the current FFmpeg and isolated fixture. Evaluate exact versions, bundled dependencies and commercial license terms again before adopting anything.

| Option | Value and footprint | Decision |
| --- | --- | --- |
| Existing FFmpeg and FFprobe | Pinned Windows ARM64 encode, decode, color, mux, crossfade, validation. CPU use measured locally. Review configured build license and codec rights independently. | Keep for output. [Filters](https://ffmpeg.org/ffmpeg-filters.html) · [Legal information](https://ffmpeg.org/legal.html) |
| Remotion | React and frame-oriented rendering. Browser and licensing overhead for product use. | Evaluate only if simple typed scenes cannot meet editor needs. [Terms](https://www.remotion.dev/docs/terms) |
| Motion Canvas | TypeScript scene animation and timeline patterns. Browser runtime and auxiliary export requirements. | Research on authored 2D motion; retain current stack. [Source](https://github.com/motion-canvas/motion-canvas) |
| Manim | Mathematical typography and scene sequencing; Python ecosystem and optional rendering dependencies. | Possible niche authoring reference. [Source](https://github.com/ManimCommunity/manim) |
| Blender | Offline animation and high-quality 3D. Native workload, GPU and asset footprint, separate GPL software obligations. | Separate optional authoring workflow, no runtime adoption. [License](https://github.com/blender/blender/blob/main/COPYING) |
| Three.js and PixiJS | Useful 3D and 2D respectively. GPU behavior and driver-dependent rasterization need measurements and a fallback. | Reserve for workloads that require their capabilities. [Three.js](https://github.com/mrdoob/three.js) · [PixiJS](https://github.com/pixijs/pixijs) |
| WebCodecs | Browser codec primitives. Container writing, codec availability, and hardware determinism remain additional contracts. | No replacement for the verified local mux and decoder. [Specification](https://www.w3.org/TR/webcodecs/) |
| Skia | Capable CPU/GPU raster and animation tooling. Native or Wasm build, font and renderer maintenance add footprint. | Evaluate only against a demonstrated typography or CPU bottleneck. [User documentation](https://skia.org/docs/user/) |
| Playwright and headless Chromium | Useful for hermetic timing or web preview tests. Separate browser, runtime and codec dependencies require pinning and offline verification. | Keep the existing isolated WebView2 test path for product UI. [Playwright](https://playwright.dev/docs/intro) · [Chromium license](https://github.com/chromium/chromium/blob/main/LICENSE) |
| Direct2D | Local Windows vector rasterization and GPU acceleration. Native interop and repeatability between devices require measurement. | Evaluate after real scene requirements are established. [Microsoft Direct2D](https://learn.microsoft.com/en-us/windows/win32/direct2d/direct2d-portal) |

The first reusable XEN style should cover bounded typography and 2D explainer graphics. It can share one original palette, a title and caption font, transition timing and an explicit aspect ratio. A typed scene description can feed a small raster backend and the existing production output checker. Unrestricted generated code and duplicate project or media stores add security and lifetime risk.

## External tooling and operational intelligence

| Repository | Decision |
| --- | --- |
| [NVIDIA SkillSpector](https://github.com/NVIDIA/SkillSpector) | Development-only candidate for reviewed isolated scanning. License, dependency pins, provider configuration and local-only behavior need separate verification on a benign skill before installation. |
| [Anthropic skills](https://github.com/anthropics/skills) | Review task packaging and workflow conventions. Review file-specific terms before reuse. |
| [ECC](https://github.com/affaan-m/ecc) | Research context and regression practices. Existing mission checkpoint and QA remain authoritative. |
| [Ponytail](https://github.com/dietrichgebert/ponytail) | Simplicity guidance has no required runtime role. |
| [Agent Reach](https://github.com/Panniantong/agent-reach) | External research workflow only. Broad account and browser access offers no justified production role. |
| [Google Workspace CLI](https://github.com/googleworkspace/cli) | Workspace-specific tool, with no dependency on XEN editing or verified export. |
| [FreeLLMAPI](https://github.com/tashfeenahmed/freellmapi) | Provider routing adds an unqualified external data and cost boundary. Excluded. |

For native operational monitoring, Windows Job Objects retain process ownership. Windows Error Reporting and ETW are candidates for a targeted diagnosis if a repeatable process or audio fault requires them. OpenTelemetry would add transport and retention obligations before providing user value to the local collector. ChatGPT MCP access requires a reviewed connection path and independent authorization. No connection, telemetry provider or dependency was activated. [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) · [MCP authorization](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization)
