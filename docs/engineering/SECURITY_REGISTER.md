# Security register

| Risk | Control and evidence | Remaining proof |
| --- | --- | --- |
| XEN-SEC-001 · Untrusted offline media | Development AppContainer with zero explicit capabilities, detached launch, child restriction, and job ownership. Selected files are copied from read-only handles and grants apply to owned snapshots only. | Clean profile, production lifecycle sign-off, and Windows Filtering Platform attribution for local timeouts. |
| XEN-SEC-002 · Downloader process authority | Authenticated public HTTPS proxy, pinned destinations, restricted FFmpeg protocols, job and stdio containment. | Separate OS-enforced network and file policy for yt-dlp/Deno. |
| XEN-SEC-003 · Tool supply chain | Offline package hashes and ARM64 headers, registry advisory checks, manual updates. | Runtime hash/signature verification, advisory-to-FFmpeg-build ancestry, and signed rollback. |
| XEN-SEC-004 · Storage exhaustion | Existing input sizes/decode limits, Windows job cancellation, owned work tree cleanup. | Hard storage quota for a faulty worker, real exhausted-volume test. |
| XEN-SEC-005 · Host publication authority | Broker rewrites trusted Studio file arguments into private staging. Host opens result without following the final reparse target and refuses hard links and overwrite. Existing export ledger verifies and publishes. | Independent Windows filesystem and race validation before release. |
| XEN-REL-004 · Crash ownership | Before resources are created, write a UUID-bound journal in the app-data store. Windows closes each owning Job Object on host termination. Startup derives the working tree and temporary profile from the exact journal ID. | Actual power-loss testing and orphan retry under injected cleanup/storage failures. |

Authoritative historical record is [SECURITY_AUDIT.md](../SECURITY_AUDIT.md).
