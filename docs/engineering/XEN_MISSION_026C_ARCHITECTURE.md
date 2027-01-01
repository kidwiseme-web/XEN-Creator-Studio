# Mission 026C architecture and activation handoff

## Project portability

Linked .xenproj files retain source identity references and existing inline settings. Portable .xenpack v2 retains the project plus all currently linked video, independent audio and graphic dependencies. Original audio mix settings, captions, titles, transition edges, logo placement and cards travel with the existing project payload. Synthesized narration travels as the rendered WAV when linked to the timeline. Model weights, scripts and diagnostic files stay out of packages.

Package v2 adds a package UUID, creation time and typed indexed mappings for video clips, audio regions, intro, outro and logo. The importer also reads v1 video-only packages. Both formats have bounded manifest and source counts, strict JSON, enforced type extensions, length and SHA-256, no archive-supplied output path, and per-kind media inspection through the existing isolated worker. App-owned import directories contain indexed media. A local receipt identifies the original imported source identities. Reopen uses that receipt only inside a direct app-owned package directory. Added, moved or changed sources need the normal relink flow.

Export deduplicates exact file identities by media family. The UI estimates the total source bytes before the native Save dialog. Packages cap at 2 GiB, at most 35 dependency entries, 512 MiB per video or audio, 20 MiB per graphic and 512 KiB manifest. The importer stages, validates and publishes under a fresh directory. It recognizes and cleans owned interrupted import stages. Import validation never starts a script or downloads a model. Native Save As and legacy opening semantics still apply.

## Custom template format and private data

The strict .xentpl schema stores one stable template UUID, revision, display name, description, planned clip frames, output preset, caption style, source-free channel levels and optional logo placement. Private asset names, file IDs, captions, title text, generated media and scripts stay out of the template. Instantiation creates independently editable schema 8 projects. The six existing versioned schema 7 template types continue. Older project schemas retain their readers. Import and duplication do not overwrite existing template files. Duplicates get a fresh template UUID. Notes explicitly entered on the template form become part of the template.

## Artifacts

The existing local catalog now distinguishes MP4, saved WAV narration, SRT captions, .xenpack and exported .xentpl. Older catalog entries default to MP4. Registration compares the exact staged file identity with the published path. The catalog retains typed provenance, optional source IDs, a digest describing the input revision and bounded project dependency counts. The interface offers filtered browsing and identity checks. The original file remains independent of catalog-only removal. Missing exact file identities and older saved-project revisions have separate indicators. Full transitive dependency graphs and arbitrary generated images are separate future cases.

## Capability governance

The native registry exposes discovery metadata for real Rust/Tauri command contracts. The existing command handlers perform input validation and hold authorization. Registry descriptions cannot cause invocation. Enumerated side effects, permission classes and policy families distinguish metadata and authority. Use JSON Schema as a future language-neutral input description, with Rust's typed contracts remaining authoritative. MCP tools and OpenAPI are useful interface references for a future authorized adapter. The current application remains local and has no additional server or external listener. [JSON Schema 2020-12](https://json-schema.org/draft/2020-12/json-schema-core) · [MCP Tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) · [OpenAPI 3.1.1](https://spec.openapis.org/oas/v3.1.1.html) · [NIST least privilege](https://csrc.nist.gov/glossary/term/least_privilege)

The research references were reviewed November 26, 2026. No source, runtime dependency or specification implementation was copied into XEN. Review licenses if a future adapter adopts an implementation. External transports and generic shell dispatch add scope and attack surface beyond local discovery. The simplest current design is a bounded immutable descriptor table backed by the existing typed handlers.

## Guardian and boundaries

| Subsystem | Protection | Evidence and scope |
| --- | --- | --- |
| Portable project | Validate manifest, maps, bounds, hashes and file types before publication. All transfer reads check cancellation. Keep AppContainer and the existing worker deadlines. | Native worker diagnostics and portable-project validation outcomes. Atomic app-owned import directory. |
| Custom template | Closed source-free fields, bounded file/catalog, optional native import, UUID check and no-overwrite export. | Native validation and explicit Save as template. No periodic scan. |
| Artifact catalog | Match staged file identity after publication. Bound row count, file sizes and path access. | Categorical registration outcomes and existing integrity status. |
| Visual registry | Validate full ZIP entry list locally, limit expansion and image dimensions, decode WebP fully, preserve hashes. | Offline audit only. Reserved visual assets excluded from release payloads. |
| Capability registry | Build-time descriptor table and native handler cross-check. | Read-only metadata. No route from a descriptor to unrestricted execution. |
| First-run performance | Keep catalog and template discovery lazy. Record exact hash, launch mode, profile reuse, window time and activation boundaries. | [Permanent policy](GUARDIAN_POLICY.md) and the 026B launch samples. |

## Future release and identity

0.1.19 stays active. Before a future separately authorized local activation, capture the current executable, installer registration, settings and app-data backups. Replay independent standard-user upgrade and rollback on ARM64. Check settings, earlier project files, catalog history, source grants and newer schema 7/8 behavior. Older Studio builds require a compatible earlier project copy for rollback. Preserve the 0.1.30 package. Run native picker, Narrator, keyboard, touch, playback and security-prompt checks. The unsigned development installer does not qualify public distribution.

Keep local project access independent of future accounts. Use a separately authorized identity, explicit association, server-side checks and consent for any file transfer. Future admin scope needs verified identity and the established provisioning and MFA rules. Future bots, skills, workflows and website templates may refer to an approved visual ID alongside a real implementation ID and permission contract. Retain the [visual audit](XEN_MISSION_026C_ASSET_AUDIT.md) and [identity design](XEN_IDENTITY_ADMIN_ARCHITECTURE.md). Missions 027, 028 and 029 remain outside implementation scope.
