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