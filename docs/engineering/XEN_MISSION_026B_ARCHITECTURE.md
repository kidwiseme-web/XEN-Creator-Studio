# Mission 026B project, template and artifact architecture

## Project identity and persistence

Studio remains the composition authority. Legacy project schemas 1–6 use their established readers. Schema 7 adds a validated built-in template ID, pinned definition version, explicit clip-plan variance and default caption style. The sequence, clip references, audio mix, captions, titles, logo, transitions and format continue through the same project validator and renderer. Schema 7 supports a saved empty template. Older executables need a compatible earlier project copy.

The local catalog has stable UUIDs for known project locations and verified MP4s. A normal save carries its ID forward across the existing atomic replacement. Duplicate and restore allocate a new path and ID. Explicitly opening a replacement at a reused path receives a new ID. External renames and cross-profile migration do not carry catalog metadata. Names, descriptions, favorite state, recency, schema, clip counts and durations are local metadata. Changing a display name does not touch a project or media file. Catalog removal only removes the row. The catalog is lazily opened when invoked, caps each record class at 512 and caps its serialized size at 8 MiB.

## Template and presets

The six version-1 definitions instantiate independent Studio projects. Quick Short and Rapid Short default to vertical output and high-contrast captions. Story and Cinematic definitions default to widescreen. The mix initializes narration at unity, original audio at 55%, music at 30% and effects at 50%. Timeline expectations are compared on the compositor’s 30 fps clock. User-selected media stays at its imported length until trimmed. An explicit override authorizes an alternative length or count. Existing controls still set caption text and style, titles, logo assets and settings, transitions, mix and production format. The template only recommends title and branding roles. Voice generation remains a separate explicit action with the qualified optional engine and its installed model. Arbitrary template import, custom template export and separate reusable brand or voice profiles remain open.

## Recovery and portability

The existing atomic save persists a user-selected file with verified identity. The app stores one latest verified save per catalog project, skipping identical content, and up to 16 named checkpoints per catalog project. Checkpoint JSON is bounded and its project bytes are hashed. Restore validates into a new file and leaves the current project on its original path. The automatic copy is refreshed after a successful save. It does not capture unsaved edits. Process interruption tests do not establish physical power-loss durability.

A linked .xenproj carries project configuration and source identities. A portable .xenpack v1 carries the linked project plus explicitly selected, already-linked videos. The action shows the estimated source bytes. The package supports inline captions, timeline, titles, transitions and mix settings. Separate audio, logo and card asset copying remains outside this version. A source-dependent caption track may need review when a source identity changes. User media stays in place. An imported copy is published inside the application’s local import directory and attached in the current session. Later reopening follows the normal native relink rules. The application does not scan personal folders.

The archive has an eight-byte magic value, four-byte little-endian manifest length, a strict versioned JSON manifest and length-delimited, uncompressed video bytes. A clip maps to a numbered asset index. It cannot supply an extracted path, link, executable entry, compression method or command. Extracted names are generated from a fixed prefix, slot index and media allowlist. Bounds are at most 20 source entries, 256 KiB manifest, 512 MiB per video and 2 GiB total. The importer opens the package read-only, rejects invalid version, length and hashes, checks free space and verifies media before atomic staged directory publication. The user can cancel during file transfer and worker inspection. A later import checks for owned staging names and regular files in the app’s import directory. It removes recognized abandoned staged files only. A canceled Windows file-selection dialog is distinct from canceling an active file transfer.

## Artifact receipts

A completed MP4 is recorded only after the existing renderer verifies its content and publishes without overwrite. The registry gets the exact verified staged file identity and checks it again against the published path. The registry stores a UUID, optional catalog project ID, canonical local location, format, size, creation time and the project-content revision digest. Project revisions make earlier outputs distinguishable without rereading their content. Missing and changed files receive separate status. Opening and revealing recheck path, extension and expected file identity. No source-media copy is made for the registry. Publication remains valid when catalog storage fails, with a visible warning. A crash between publication and registration can leave a valid uncatalogued output.

## Threat model and release gates

| Trust boundary | Enforced control | Remaining verification |
| --- | --- | --- |
| Project JSON and revisions | Schema, file size, Windows identity, bounded fields and sequence checks. Native project selection does not grant file access to declared sources. | Repeat historical schema and native picker acceptance. |
| Portable packages | Closed manifest, size/rate limits, no extracted path input, no compressed expansion or executable entry, exact SHA-256, AppContainer probe, staging and no-overwrite publication. | Representative GUI import, interrupted transfer at device level and additional media types. |
| Artifact open and reveal | ID to local catalog record, canonical path, supported suffix and match to verified published Windows identity. | Exact desktop replay of native artifact opening and human playback. |
| Checkpoints | App-owned paths, non-reparse folders, bounded records, same-project identity and digest check. Restore publishes a new project. | Wider Windows interruption and disk exhaustion cases. |
| Guardian | Shared fixed 32-event ring and nonblocking contention handling. Categorical project and artifact outcomes carry no paths, media content or user text. | Complete failure-family coverage remains incremental. |
| Optional model and media processes | Existing tool and model verification, user selection, Job Object, restricted handles and AppContainer remain authoritative. | Previously deferred model redistribution and physical playback checks. |

## Authentication handoff

Projects, templates and artifacts remain local. A future account link should reference a local stable ID with explicit authorization. Connected storage, file transfer and sharing need separate capability and consent. Administrative provisioning, MFA, server-side permissions and auditability remain independently gated by the [identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md). No account or deployment work is part of Mission 026B.
