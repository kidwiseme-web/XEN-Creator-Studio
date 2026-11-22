# Mission 003 security audit

Audited November 21, 2026 on Windows ARM64. This is a source review and local verification of XEN's media paths. It does not establish an operating-system sandbox for media tools.

| Path | Enforced behavior |
| --- | --- |
| Rust job intake | Analysis and download require public HTTPS URLs on port 443 without embedded credentials. The loopback HTTP fixture exception is compiled into Rust tests only. |
| yt-dlp extraction and downloads | Each operation starts an authenticated, ephemeral loopback HTTP proxy. The proxy accepts only CONNECT to port 443. It blocks reserved destination names and addresses, resolves each new destination, rejects the entire answer set if it contains any forbidden IP, and connects directly to the validated numeric socket address. TLS and certificate verification remain between yt-dlp and the public host. |
| yt-dlp child runtime | XEN ignores user tool configurations and disables plugins, yt-dlp cache, remote JavaScript components, and alternative JS runtimes. Bundled Deno runs the packaged YouTube challenge solver without requested network, subprocess, environment or arbitrary file permissions. yt-dlp invokes Deno in cached-only mode with no remote imports, config, or prompts. |
| Downloads and post-processing | Native yt-dlp handles the allowed HTTPS and segmented media protocols. FFmpeg input is limited to file/pipe and approved standalone demuxers. FFprobe is limited to local files and standalone demuxers. Output stays in a unique staging directory under the user-selected destination through media verification and non-overwriting publication. |
| WebView2 images | Rust fetches HTTPS thumbnails through the same guarded proxy, caps redirects at five and body size at 2 MiB, and accepts JPEG, PNG and WebP signatures. WebView2 receives an image data URL and CSP restricts image sources to self and data. |

New tunnels caused by redirects, format/CDN requests, or fresh DNS answers receive the same decision. The guard rejects loopback, private, link-local and metadata addresses, carrier-grade NAT, multicast, and other reserved ranges. IPv4-mapped IPv6 is classified as IPv4. A changed DNS answer on a later connection is revalidated. Connecting to the checked IP directly removes the second application-level DNS lookup between validation and connect.

## Verification scope

The security unit tests cover acceptance and denial of address classes, mixed-answer rejection, fresh DNS sets and pinned endpoints, URL/CONNECT parsing, per-job proxy authentication, and denial at the live proxy boundary. Tests use synthetic DNS answers and do not contact metadata services. See the QA report for observed packaged-app results.

## Residual risks

- The proxy controls sockets that use it. XEN relies on its pinned yt-dlp build and enabled request handlers to honor the explicit proxy. The Windows Job Object manages process lifetime and does not impose egress or filesystem restrictions. A compromised or vulnerable native tool remains an issue for the user's Windows account.
- Public-looking addresses can still be routed internally by an enterprise network, VPN, NAT, or custom local route. TCP pinning prevents the normal DNS check-to-connect race for proxy connections, with the operating system and network routes still trusted.
- TLS tunnels are opaque to the proxy. It filters destination sockets, while yt-dlp performs normal TLS validation and handles redirects and media responses. An allowed public server can relay a request from its own environment.
- Native demuxers process untrusted media. FFmpeg's file protocol is needed for staged inputs, and the standalone demuxer allowlist reduces nested reads. It does not provide a filesystem sandbox. Sibling executables, Windows dependencies, and the selected destination are trusted. Abrupt machine termination can leave staging data for manual cleanup.
- HTTP-only hosts, custom HTTPS ports, IP ranges treated as nonpublic, and unsupported downloader protocols are intentionally rejected. Site authentication, DRM, and platform restrictions remain out of scope.

Read the release-readiness report before distributing the package. The next security step is to evaluate operating-system isolation for tool processes and test enforcement with a clean Windows ARM64 account.

## Mission 004 Windows process containment

Each launched tool is assigned to a non-inheritable, kill-on-close Windows Job Object by the PROC_THREAD_ATTRIBUTE_JOB_LIST creation attribute. The handle-list attribute grants only null stdin and the stdout and stderr pipes. A failed creation remains a tool-start error. Job closure stops the tree on cancel, timeout and process exit. A normal app window close cancels in-flight tools and gives them up to eight seconds to clean up.

Launches use an explicit application path, a Unicode argument/environment block, the Windows system PATH, and a new scratch directory for the working directory, TEMP, TMP and the Deno cache. They drop inherited proxy overrides, home/application-data settings, Python paths and Deno credentials. The OS still grants same-user access according to the caller's token and ACLs. Windows history actions accept standard drive and UNC paths and regular media files, reject special device and stream paths and reparse-point files, and run shell operations off the UI thread. The publisher checks that staging is still a regular directory and retains its no-overwrite move.

| Candidate | Decision |
| --- | --- |
| Windows Job Objects | Use creation-time membership for native lifecycle containment. The default job prohibits ordinary breakaway. A job is a process lifetime boundary. [Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) · [Creation attributes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) |
| Restricted token and ACLs | A restricting SID can change discretionary access checks. A complete policy needs explicit access for the loader, CA/OS facilities, the bundled tools, temporary files, and selected output. Shared same-user ACLs and a scratch directory alone leave same-user reads available. [Restricted tokens](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens) |
| AppContainer | A promising separate sandbox. The plain Windows portable tools would need compatible file grants and a broker design for proxy traffic. Default AppContainer loopback restrictions make a localhost exemption an unsuitable portable default. [AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) · [Windows IPC and loopback](https://learn.microsoft.com/en-us/windows/apps/develop/communication/interprocess-communication) |
| Windows Filtering Platform | System-level egress policy would need filter-management privileges or a separately authorized deployment. Mission 004 retains the existing authenticated application proxy. [WFP access rights](https://learn.microsoft.com/en-us/windows/win32/fwp/access-right-identifiers) |

The proxy still validates a destination before opening a tunnel, pins the resolved socket endpoint, and rejects disallowed redirected thumbnail destinations before following them. Local validation models changing DNS answers with synthetic data and uses controlled listeners for live policy tests. A separate ordinary same-user file and loopback fixture tests the limits of the Windows job without contacting private infrastructure or changing network policy. A native tool retaining normal account rights can create its own sockets and access same-user files. OS-level network and filesystem enforcement remain open. A forced crash or power loss can leave scratch or staging directories after Windows closes the jobs.


## Mission 006 queue and playlist boundary

The queue write path validates HTTPS URLs, default ports, normal Windows destinations, UUIDs, duplicate pending links and the 100-job cap. Startup uses local settings and file identity. Download and playlist work continue to use the public HTTPS guard, restricted proxy, explicit subprocess arguments and creation-time Windows Job Object assignment. Playlist preview performs bounded metadata extraction only. The application constructs individual watch URLs for accepted entries and limits preview thumbnail retrieval to four public HTTPS images through the guarded proxy.

Staging recovery validates the expected stage name, rejects reparse points at the staging entry, and uses a no-overwrite rename for quarantine. A verified publication receipt uses the Windows file identity, size and modification time to reconcile local history. Filesystem or hardware corruption and adversarial same-user changes remain outside this recovery guarantee. An abrupt stop between directory creation and durable registration can leave an empty staging directory. Quarantined files remain available for manual review.

Seven JS model tests, 21 Rust native unit and regression tests, and five integration tests passed. Coverage includes unsafe schemes and authorities, private addresses and redirects, Windows path traversal and device paths, restricted process lifecycle, fixture cancellation during mux, and intact existing destinations. Operating-system network and filesystem containment remain open.


## Mission 008 Studio boundary

The native picker is the authority for import, project open, Save As and export destination. Frontend commands have no path argument for these actions. A project is bounded versioned JSON with an inert source basename and Windows identity. Reopening requires the user to locate a source unless the exact same file is already granted in the current session. Unknown fields, path-like names, invalid times, unsupported file types, reparse-point files and network drive paths are rejected. Source access is held read-only while attached. Existing download access policy, IPC, tool configuration and subprocess lifecycle are preserved.

Studio uses the existing absolute executable and Win32 Job Object runner. FFmpeg CLI filters are generated from typed numeric fields. Local demuxers and the file protocol are allowlisted. Preview generates a bounded temporary MP4 and exposes only the current opaque asset through a WebView2 virtual protocol. This is an in-process URL handler. It creates no network listener. One MiB HTTP ranges are accepted for seeking, and neither source media nor arbitrary paths are accepted as preview URLs.

Completed render publication requires expected track codecs, dimensions, frame count, duration and full decode. The destination remains untouched on verification failure or cancellation. Same-volume staging is retained in a bounded recovery record, and recognized interrupted staging can be quarantined. Preview and staging have separate cleanup. These controls do not establish OS-enforced file or network confinement of the native child processes. Same-user manipulation of the filesystem and blocking OS media APIs remain outside the guarantees of this build. Studio source/project restrictions operate after the user chooses the file in the Windows picker.

Source and bounds checks, no-overwrite behavior, the storage preflight and native decode verification were exercised with generated media. See the [current QA report](QA_REPORT.md).

## Mission 009 Studio changes

Native pickers authorize individual sources. The still-image decoder uses a read-only ordinary local file, a restricted FFmpeg demuxer/protocol, size/dimension/allocation bounds and a private sanitized PNG. Runtime preview URLs contain active random IDs only. Projects contain display names and identities with asset access reacquired through pickers. Exports use an identified sibling staging directory, a verified file identity receipt, and atomic no-replace publication. Unfamiliar recovery paths are left alone.

The existing restricted process job tracks tool lifetime and terminates its descendants. Same-user file and loopback access remain possible at the OS level. The native FFmpeg build continues to parse user-selected media. Track upstream parser advisories and take OS-level containment through a separate design and test decision.

## Mission 010 worker isolation planning

The existing ARM64 Job Object and scoped inherited handles protect lifetime. The existing routing and FFmpeg format/protocol restrictions remain application controls. The owned denial/allowance fixtures continue to show ordinary same-user filesystem and loopback capability. No OS isolation was added in this mission.

Prototype a capability-free AppContainer for the offline Studio tools before pursuing downloader isolation. Start with a dedicated per-user identity and scratch space, read-only grants tied to an authorized input, short-lived staging authority, and host-owned publication. Test expected and denied access, cancellation, cleanup, scoped handles, and fresh account setup against exact ARM64 executables. Retain Job Objects outside the new boundary. Restricted tokens alone lack independent network enforcement. A downloader container needs a separately evaluated authenticated broker. Confirm yt-dlp, FFmpeg, FFprobe and Deno interoperability without a broad loopback exemption. [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) · [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) · [Restricted tokens](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens)

## Mission 011 AppContainer evidence

A capability-free test-scoped AppContainer blocked direct reads and writes to synthetic private and publication files, an external TCP/443 connection, and child creation. Both local-network attempts failed with bounded timeouts and zero accepts. Normal-context controls reached both live listeners before and after the isolated attempts. The contained worker verified and broker-published an MP4, and the harness observed PID exit after cancellation and timeout. The release has the existing worker containment. See the [prototype evidence and limitations](xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md).

## Mission 012 broker and dependency review

The integrated broker writes an intent journal before creating an operation UUID's profile or tree. A per-store exclusive lock guards launch and cleanup. Recovery derives owned resource names from validated schema and UUID and preserves errors for retry. Source media is opened read-only and copied into an independent package-SID-scoped directory. The result is opened with reparse-point protection, rejects unexpected hard links, and transfers into the existing host staging with no replacement. The host continues to require expected format, streams and full decode before final publication. A job created before launch controls lifetime, and the isolated token has a child restriction. The development flag is disabled by default and never retries a failed isolated command uncontained.

Mission 012 npm audit returned zero advisories across the 85-package graph. The OSV batch scan returned the same six crate versions and seven IDs already listed in the [release inventory](RELEASE_READINESS.md) across 494 crates.io lock entries. A Windows ARM64 Cargo tree check excluded all six. The bundled media tools remain separately pinned and require vendor and commit-level advisory mapping. No dependency versions changed. Scratch quotas, independent filesystem and WFP attribution tests, true power loss, runtime tool identity, and supply-chain signing remain in the [security register](engineering/SECURITY_REGISTER.md).


The npm outdated query identified TypeScript 5.9.3 and Vite 7.3.8 as the newest compatible versions for the current declared ranges, with newer major versions available. The zero-advisory npm result and direct engineering scope did not warrant a major upgrade. OSV does not cover the installed toolchains, operating-system WebView2 or vendored binaries. The selected FFmpeg upstream ancestry checks are in the research register.
