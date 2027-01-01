# Security threat model

Source review · November 21, 2026 · Windows ARM64 · 0.1.4 baseline and proposed Studio boundaries

## Scope and actors

The production binary is an interactive, same-user Tauri application. Users initiate URLs, downloads and local shell operations. Build/release operators stage trusted tools. Research scripts and compiled test fixtures are separate from the portable binary. A remote publisher controls metadata, redirects and media bytes. A project or model provider can deliver untrusted files. A compromised media worker could exercise inherited user authority. An account integrator could misroute a sensitive upload. Local admin, physical compromise and malicious operating-system updates are outside this boundary.

Protect original media, local project data, verified outputs, history, private network endpoints, token storage, tool integrity and the user's approval for every external transfer. The current package has no publishing or AI worker and has no automatic updater.

## Established controls

| Boundary | Current behavior and evidence | Required Studio invariant |
| --- | --- | --- |
| Renderer → Rust | Tauri typed commands in [main.rs](../../src-tauri/src/main.rs#L182), narrow dialog plugin grant in [main.json](../../src-tauri/capabilities/main.json), CSP in [tauri.conf.json](../../src-tauri/tauri.conf.json). Native IPC commands own their argument validation. | Separate project, preview and export commands. Restrict by window/capability as applicable. All asset IDs map through file grants. No filesystem or generic shell bridge. |
| URL → network | [engine.rs](../../src-tauri/src/engine.rs#L60) constructs a guarded gateway and pinned tools. [network.rs](../../src-tauri/src/network.rs#L132) validates public HTTPS and [tunnel](../../src-tauri/src/network.rs#L289) resolves and pins a checked public address with per-job authentication. | Preserve downloader policy. Local editor/analysis worker has no network. Credentialed publishing uses a separate broker and exact endpoint policy. |
| Tool lifecycle | [process_windows.rs](../../src-tauri/src/process_windows.rs#L105) provides executable identity by path, a constrained environment and explicit pipe/job attributes at creation. [process.rs](../../src-tauri/src/process.rs#L277) tests that ordinary same-user file/loopback access still works. The pinned tools are checked during packaging. [Tool discovery](../../src-tauri/src/engine.rs#L34) checks sibling files and canonicalizes the directory, with no runtime hash check. | Worker lifetime and OS file/network restrictions need separate enforcement. Recheck pinned tool identity and harden replacement/update transactions. |
| Media → local files | [FFprobe verification](../../src-tauri/src/engine.rs#L670) restricts demuxers and file protocols. [Queue receipt](../../src-tauri/src/queue_store.rs#L151) checks verified file identity. Publication uses [non-overwriting move](../../src-tauri/src/engine.rs#L755). | Originals read-only, quota-bounded stage, verifiable output, stable asset/parent identity and explicit destination. Validate project IDs, path roots and stage ownership; resolve reparse points and validate final handles. |
| Clipboard and shell | [Clipboard](../../src-tauri/src/main.rs#L352) reads bounded Unicode on an invoked command with renderer opt-in UI. [History shell action](../../src-tauri/src/main.rs#L390) resolves a selected ID and checks the path before Windows delegation. | Keep explicit app actions, avoid reading clipboard in workers, and grant caution around renderer authority. Require reviewed verified output for reveal/publish. |

## Prioritized plausible scenarios

| Priority | Input and impact | Mitigation and validation |
| --- | --- | --- |
| P0 | Untrusted media reaches native parsers. A worker defect could affect same-user media or secrets with current token privileges. | Separate local worker with no network capability plus ACL/handle-granted input and per-job scratch/output. Explicit media demuxers and time/memory limits. Validate known-good jobs and file/network denials with benign canaries on disposable ARM64 setup. |
| P0 | Renderer compromise or tampered project controls paths, timing, filter text, captions or huge assets. Unexpected reference resolution could expose or overwrite local data. | Typed graphs, no user-provided FFmpeg switches/filter language, generated filename-safe text resources, bounded JSON/metadata, canonical asset grant and verified final handle, no-replace publish. Test invalid project schema, stale asset identities, oversized metadata and mismatched grants. |
| P0 before publishing | Stale project or wrong account/audience is uploaded. Service tokens appear in logs or an editor. | Separate broker sees least-scope tokens in OS-backed storage, binds verified hash, destination account, audience and metadata to approval. Short-lived authorization, revoke, explicit send, reconcile status and redact errors. |
| P1 | Dependency or update substitution changes a tool, model or code. Optional model or plugin can execute unexpected code or leak inputs. | Pin digests and signatures, trusted publisher manifests, license evidence, allowlisted weights, no arbitrary plugins or executable serialization. Restrict activation, cache and update paths, and preserve rollback. |
| P1 | Crash, scratch leak or abusive time/dimensions degrade privacy/availability. | Quotas, bounded cleanup, no telemetry, minimal redacted diagnostics. Separate disposable project autosave and upload receipts. Prove both interrupted states and repeatable clean shutdown. |

These are architecture scenarios. Existing Job Object tests and public HTTPS app checks give bounded assurance. No malicious inputs or bypass tests were used. Development and desktop QA use test-only loopback fixtures/debugger. Production settings and runtime capability stay unchanged.

## Windows isolation design choices

- **Restricted token and ACLs.** Reduce privileges and access checks via restricted SIDs and ACLs. Test explicit source/scratch grants and handle inheritance. Network egress needs a separate control. Keep creation-time Job Object lifecycle. [CreateRestrictedToken](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-createrestrictedtoken)
- **AppContainer local worker.** First choice to prototype for FFmpeg/FFprobe, with no network capabilities, private scratch and read-only selected inputs. Validate font loading, verified child startup, process job compatibility, FFmpeg codecs and GPU separately. Start CPU. Try documented IPC or controlled handles, keeping Windows loopback isolation intact. Creation-time security capabilities require a native worker prototype. Tauri host stays broker. [AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation)
- **Brokered download worker.** Downloads need network. AppContainer's localhost constraints can conflict with the existing proxy. Design a separate authenticated grant/broker design and prove its compatibility before changing current behavior. Firewall/WFP policy/service options may depend on admin or managed deployment. They are not the default for the current portable package. [Windows IPC](https://learn.microsoft.com/en-us/windows/apps/develop/communication/interprocess-communication) · [Windows Filtering Platform](https://learn.microsoft.com/en-us/windows/win32/fwp/windows-filtering-platform-start-page)
- **Job limits and process mitigations.** Retain kill-on-close, handle controls and bounded memory/CPU. Consider compatible process mitigations in small tests. These are defense in depth. [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)

Gate public distribution of expanded untrusted-media paths on an evaluated real OS access boundary, signed/verifiable distribution dependencies and clean ARM64 testing. Scope account publishing to a later review. No administrator policy or system security setting was changed.

Repository: C:/Users/frank/OneDrive/Desktop/XEN-Media-Downloader
Version: 236E8571C43541D18CC95D88900A63B3308A6707886A659836C6FFD5193D36C3
## Mission 023 timeline boundary

Studio sends opaque clip UUIDs, a bounded action and optional time or target UUID through typed native commands. The backend validates membership, capacity, source attachment and frame bounds before committing changes. Same-source duplication and splitting preserve the native file identity and retain read-only authorization. Project files carry names and identities only. Unsupported schemas, invalid ranges, repeated clip IDs and unsafe names fail before commit. History can reuse a still-held source and is bounded by both edit and source counts.

Library drag accepts only opaque catalog IDs. All items route through the existing native Library resolver with identity checks and scoped file handles. A malformed, missing, cancelled or oversized batch leaves the timeline intact. Native file drops remain outside the authorized timeline API. Preview serving continues to expose a verified owned proxy for the selected source ID only. Source and proxy validation, AppContainer network/file restrictions, bounded job lifecycle and verified no-overwrite publication stay in force.

Keep XEN-LIB-004 open. Ordinary operation gains no network listener, and loopback developer instrumentation is a separate test condition. Keep XEN-PLAY-001 and human A/V, touch and Narrator verification independent from UI media-clock observations.


## Mission 024 audio boundary

Native selection and approved Library UUIDs authorize audio. The Audio Studio retains read-only handles and rechecks file identity for jobs. Typed project settings validate sample arithmetic, source and program bounds, clip caps and gain. Bounded metadata and waveform decoding use AppContainer. Preview and export use tracked derivatives and the existing verified publication and recovery path. Model acquisition and local speech worker authorization remain separate. [Audio architecture](../engineering/XEN_MISSION_024_ARCHITECTURE.md)

## Mission 024B local voice

- Trust the compiled dependency manifest and pinned archive evidence. Treat the selected pack as untrusted before hashing each consumed file. Snapshot and rehash in the AppContainer job before loading model graphs or DLLs.
- Keep the zero-capability process and creation-time Job Object. The typed route creates a fixed Piper invocation, passes private script data in an owned staged file, and suppresses raw inference diagnostics in application IPC. Platform checks and model-notice review are separate controls.
- Keep voice journals apart from older Studio media journals. Stage installs and generated output in application-owned folders and limit recovery to recognized staging names. Keep generated WAV and script provenance independent of the removable model pack.
- Verify complete bounded PCM and worker segment offsets before commit. Serve only owned WAV IDs through the existing scoped preview protocol, and register generated audio through the existing catalog source identity checks. Exact applicant folder approval uses the native picker.
- The current prototype stores the original script locally with its generated asset. Shared-machine access, backup protection, private script retention and future optional pack redistribution policy remain independent considerations. See the [024B report](../engineering/XEN_MISSION_024B_REPORT.md).

## Mission 026D sequence and remote-compute boundaries

| Threat | Current treatment and evidence |
| --- | --- |
| Repeated decoder allocation and excessive buffering | Each timeline occurrence has its own decoder input and retains existing clip, format, thread and duration bounds. The sequence filter graph has a fixed frame queue ceiling. Guardian records a typed resource failure and optional Windows job peak. Do not infer a system memory cap from that frame counter. |
| Malformed media and other codec allocations | Keep hash-pinned tools, AppContainer filesystem grants, owned Job Objects and deadlines. Treat decoder errors as failed production. No original writes or partial output activation. |
| Storage pressure and recovery abuse | Check real staging space before each unique source copy. Verify destination capacity and identity through existing transport and publication checks. Recover only the entries and files owned by validated staging journals. Keep user and historical artifacts out of cleanup. |
| Contention and orphaned workers | Keep one Studio job slot, the isolated broker lock, serial Download execution and owned-job shutdown. Cross-workspace contention remains measurable. Never end unrelated Windows processes. |
| Remote impersonation, forged output, network interruption | There is no enabled remote execution. A future pilot would require authenticated worker identity, signed worker/tool scope, transport protections, bounded job semantics, independent artifact validation and a verified cleanup receipt. |
| Credential exposure, outbound media, cost and quota | The local capability registry does not invoke arbitrary operations. A future remote route must reject unapproved data classes or uncertain charges, require expiring scoped credentials and fail closed on stale capacity or quota. Local fallback remains available when the request is safe. |

[Resource and activation design](../engineering/XEN_MISSION_026D_ARCHITECTURE.md)

## Mission 027B identity and infrastructure

| Threat | Control and evidence | Remaining verification |
| --- | --- | --- |
| Credential theft, refresh replay, WebView compromise or secret leakage | Windows DPAPI binds remembered refresh credentials to the user, profile and provider. Access JWT and password stay out of persisted WebView state. Auth operations use the native request boundary and redacted outcomes. Native vault isolation passed. | Exact running-app restart, refresh, offline sign-out, revocation and log/process evidence remain open. |
| Token substitution, fixation or OAuth callback manipulation | Native requires provider-backed user verification and exact issuer, audience, UUID subject/session and expiration. Unit checks passed. Owner-operated OAuth uses issuer, state and PKCE validation. The old callback failure closed the path before token exchange. | Verify supported issuer-aware callback and true live native lifecycle. |
| Enumeration and credential stuffing | Generic registration, resend and recovery notices. Native exposes redacted rate-limit and unavailable states and never automatically repeats auth writes. | Hosted email and controlled rate-limit qualification. |
| Cross-account access, insecure object references, definer abuse, service-role exposure, privilege escalation or stale sessions | Profile RLS checks account UUID and live session, verified email, active state, and MFA assurance. Authenticated has only column-scoped update with no delete. The public RPC uses invoker rights and fixed search path. The private definer helper and trigger use fixed search paths and limited grants. Audit storage has RLS and no client table grants. A synthetic PostgreSQL run verified grants, MFA, revocation and two-account ownership. | Hosted migration, hosted denial tests and PostgREST direct API qualification. The application receives only a publishable configuration key. |
| Wrong resource, connector misuse, outage or unapproved cost | Exact registry identities, Free project, TLS hostname verification, no paid capacity and a migration digest allowlist. CLI and native request deadlines bound waiting. Guarded cancellation requires checking schema and ledger following an interrupted write. | Authenticated CLI receipt and XEN development application/provider failure replay. |
