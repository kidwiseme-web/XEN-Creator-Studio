# Research register

| Source | Date/version and conclusion | Application and evidence |
| --- | --- | --- |
| [Microsoft AppContainer launch](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer) and [profile control](https://learn.microsoft.com/en-us/windows/win32/api/userenv/nf-userenv-createappcontainerprofile) | Consulted 2026-11-21. Packages have per-user profiles and SID grants, with filesystem and capability semantics applied at launch. | Tested on Windows 11 build 26200.9457 with zero explicit capabilities. Background lifecycle behavior across other versions remains unverified. |
| [Microsoft CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) and [reparse controls](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-operations) | Consulted 2026-11-21. Sharing and reparse flags govern the opened file and do not lock every ancestor. | Use ordinary handle-backed inputs and output checks. Same-user path manipulation protection remains scoped. |
| [Microsoft filtering audit origins](https://learn.microsoft.com/en-us/windows/security/operating-system-security/network-security/windows-firewall/filter-origin-documentation) | Consulted 2026-11-21. WFP audit can attribute drop events. | A timeout with successful adjacent controls supports connection failure. Specific WFP rule attribution remains open. |
| [Tauri 2 capabilities](https://v2.tauri.app/security/capabilities/) | Consulted 2026-11-21. Browser capability grants apply per window/webview and can combine. | Existing pathless picker IPC remains the Studio authority. No new native command or capability for worker configuration. |
| [FFmpeg security](https://ffmpeg.org/security.html) and [FFmpeg downloads](https://ffmpeg.org/download.html) | Consulted 2026-11-21. Security fixes appear by specific commits and release backports. | Compare pinned snapshot ancestry and enabled libraries before replacement. A registry audit does not cover the native tools. |
| [RustSec OSV](https://osv.dev/) and [Chrono maintenance advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) | Queried 2026-11-21. Lockfile-wide hits include platform-specific and maintenance records. | Intersect with the Windows ARM64 target tree. See [release inventory](../RELEASE_READINESS.md). |
| [Microsoft Task Scheduler](https://learn.microsoft.com/en-us/windows/win32/taskschd/about-the-task-scheduler) | Consulted 2026-11-21. Scheduler adds durable triggers, security contexts and power conditions when work must outlive the app. | No current workflow requires external scheduling. Reassess when unattended, visible maintenance has a demonstrated benefit. |

The FFmpeg upstream compare API reports that the pinned ref 11337618b2 descends from the sampled fixes c41a70b6 for CVE-2025-59734, 144af8f8 for CVE-2026-30999, and c23d4da3 for CVE-2026-8461. This checks selected source ancestry. Full native tool and enabled library advisory coverage remains open. [FFmpeg security list](https://ffmpeg.org/security.html) · [upstream comparison](https://github.com/FFmpeg/FFmpeg/compare/c23d4da3128c279b714b282e6ec292e8755007e3...11337618b2)

## Mission 013 research

- Windows final-path resolution supports validation from an already-open file or directory handle. The broker also checks reparse attributes and Windows identity. [Microsoft GetFinalPathNameByHandleW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)
- Network denial attribution requires a WFP event or another attributable system observation. The probe recorded error codes and live controls. The non-invasive event query yielded no matching evidence. [Microsoft WFP filter origin](https://learn.microsoft.com/en-us/windows/security/operating-system-security/network-security/windows-firewall/filter-origin-documentation)
- A separate OS account and fresh application data have different test scope. Mission 013 used the approved same-account profile alternative. [Microsoft Windows account management](https://support.microsoft.com/en-au/windows/security/identity-signin/manage-user-accounts-in-windows)
- Follow exact source or build ancestry separately from npm and Rust registry advisories. [FFmpeg security](https://ffmpeg.org/security.html) · [yt-dlp advisories](https://github.com/yt-dlp/yt-dlp/security/advisories) · [Deno advisories](https://github.com/denoland/deno/security/advisories)

## Mission 014 research

- WebView2 distinguishes browser and editing keys. Native and web command ownership need verification with an actual foreground app. [WebView2 settings](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2settings?view=webview2-winrt-1.0.1462.37) · [Windows keyboard interaction](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions)
- Change a checked object's DACL through its handle. Merge the explicit job SID entry and preserve the existing DACL. Reject null DACLs and retain host journal cleanup. [SetSecurityInfo](https://learn.microsoft.com/en-us/windows/win32/api/aclapi/nf-aclapi-setsecurityinfo) · [SetEntriesInAclW](https://learn.microsoft.com/en-us/windows/win32/api/aclapi/nf-aclapi-setentriesinaclw)
- Compare visible focus, task-oriented panels and status against the actual desktop. [UX audit and sources](UX_PRODUCT_AUDIT.md)

## Mission 021C

Primary Microsoft sources and reproducible ARM64 audio clock, buffering, and native playback measurements are indexed in [the playback investigation](XEN_PLAYBACK_INVESTIGATION.md).

## Mission 022C findings

Reviewed official SQLite, FFprobe, Tauri, Microsoft filesystem and Windows Sandbox material on November 24, 2026. Reused bounded native worker processing, SQLite and Windows normalization. FTS5 and a new playback engine were deferred to preserve existing substring semantics and avoid unnecessary dependencies. [Decisions and sources](XEN_MISSION_022C_ARCHITECTURE.md)

## Mission 023 Studio architecture

Reviewed official Shotcut, Kdenlive, MLT, OpenShot, OpenTimelineIO, FFmpeg and FFprobe sources. Adopt a contiguous native timeline with integer timing, separately identified clip instances, proxy ownership, and an independent decode gate. The [Studio rationale](XEN_MISSION_023_ARCHITECTURE.md) records links and rejected runtime substitutions.

## Mission 024

Nine owner attachments were inspected and statically classified. Confirmed duplicate PDFs, 1,000 JSON records, 814 distinct author names and eight ZIP members. Record exact provenance and original XEN concepts in the [knowledge register](XEN_CREATIVE_KNOWLEDGE_REGISTER.md). [Audio architecture and voice sources](XEN_MISSION_024_ARCHITECTURE.md) record the independently sourced engineering decisions.

## Mission 024B

The 2.0 release removed the legacy embedded phonemizer. Use the exact pins and research links in the [voice record](XEN_MISSION_024B_REPORT.md). Retain the Mission 024 creative knowledge register and its provenance.

## Mission 025 local speech and finishing evidence

- The immutable [Sherpa Whisper conversion revision](https://huggingface.co/csukuangfj/sherpa-onnx-whisper-tiny.en/tree/d026532c022fa99fd789d6b32446a1df7b6bfc43), [Sherpa ARM64 binaries](https://k2-fsa.github.io/sherpa/onnx/install/windows/generated/download/windows_arm64.html), [published CLI](https://raw.githubusercontent.com/k2-fsa/sherpa-onnx/v2.0.3/sherpa-onnx/csrc/sherpa-onnx-offline.cc), and [upstream Whisper license](https://github.com/openai/whisper/blob/main/LICENSE) support the bounded local proof. Conversion and transitive redistribution review remains open.
- [FFmpeg subtitle filter](https://github.com/FFmpeg/FFmpeg/blob/master/libavfilter/vf_subtitles.c) and [libass parser](https://github.com/libass/libass/blob/master/libass/ass_parse.c) informed typed, staged subtitle rendering. Native frame evidence and known gaps are in the [Mission 025 report](XEN_MISSION_025_REPORT.md).

## Mission 025B long-form Whisper

2026-11-26. The Whisper reference uses 30-second model contexts and advances through longer signals. The pinned Sherpa-ONNX CLI accepts bounded WAV batches and returns JSON in argument order. The existing local native pack is sufficient for the implementation. Alternative runtime adoption and any word-level or speech-activity claims require separate evidence. [Mission architecture](XEN_MISSION_025B_ARCHITECTURE.md)

## Mission 026 reproducible media and external research

2026-11-26. See the pinned Lemo Opuscar source and mixed-license review, comparative renderer assessment, external tooling eligibility and original deterministic fixture. [Research and eligibility](XEN_MISSION_026_RESEARCH.md)

## Mission 026B preserved research

Retain the original Mission 026 Motion proof, exact deterministic output, source eligibility and crossfade measurements. Use a shared frame/sample contract and explicit asset authority before proposing product integration. Keep external style, upstream scripts and unqualified dependencies outside XEN. [Research evidence](XEN_MISSION_026_RESEARCH.md)

## Mission 026C visual and capability research

The owner-supplied WebPs have local-only IDs and independent archive, decode and visual findings. The capability registry adopts a typed local metadata contract. MCP, OpenAPI and JSON Schema inform future adapter design. Motion stays an original isolated experiment. [Visual audit](XEN_MISSION_026C_ASSET_AUDIT.md) · [Capability research](XEN_MISSION_026C_ARCHITECTURE.md#capability-governance)

## Mission 026D Compute Fabric

The local execution and zero-cost provider comparison lives in the [026D architecture and research](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research). All quoted limits are from official docs. No provider account, storage, service or remote runner was activated.

## Mission 027 provisioning references

GitHub private creation and permission requirements were checked against the [official REST docs](https://docs.github.com/en/rest/repos/repos#create-a-repository-for-the-authenticated-user) and [fine-grained token docs](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens). Supabase organizational provisioning requires an authenticated [Management API](https://supabase.com/docs/reference/api/v1-create-an-organization) or dashboard and an account-wide [Free capacity check](https://supabase.com/docs/guides/platform/billing-on-supabase). The [MCP scope parameters](https://supabase.com/docs/guides/ai-tools/mcp) distinguish target scoping and read-only access. The [CLI reference](https://supabase.com/docs/reference/cli/global-flags) documents native credential storage and its plaintext fallback.

Mission 027B traced the Codex callback issuer compatibility change and verified a project-scoped TLS database route. Supabase migration guidance requires application and history via migration tooling. [Primary sources and tested recovery lane](XEN_MISSION_027B_CHECKPOINT.md)
