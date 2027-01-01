# Future roadmap

All entries below are planned. Ship in separate gated missions after requirements, research, threat model and measurable acceptance checks.

- **XEN Studio.** Multi-clip editing, timeline architecture, audio tracks, captions and subtitles, reusable templates, export presets, batch media processing, audio normalization, Smart Clips, and Creator automation. [Studio roadmap](../xen-studio/IMPLEMENTATION_ROADMAP.md)
- **XEN Media Library.** Folder-based indexing, individual video inspection, thumbnails, metadata extraction, visual content analysis, audio transcription, descriptive asset names and searchable tags, collections and favorites, duplicate detection, safe physical renaming with approval and recovery, drag-and-drop into Studio, local-first storage, and optional AI-assisted semantic search. Personal Grok-generated media stays outside this mission. [Media Library architecture](../future-product/XEN_MEDIA_LIBRARY_ARCHITECTURE.md)
- **XEN Voice.** Local voice generation, voice library, narration assets, pronunciation controls, speech-to-text, caption generation, optional cloud voice providers, consent and licensing controls. [Voice research](../future-product/XEN_VOICE_RESEARCH.md)
- **AI and integrations.** Optional local AI, OpenAI API integration, AI-assisted editing, image generation, media understanding, optional MCP connector architecture, external media storage, publishing integrations, and automation workflows. [AI engine research](../xen-studio/AI_ENGINE_RESEARCH.md)
- **Commercial readiness.** Product identity and branding, professional website, secure downloads, Windows ARM64 and x64, installer and code signing strategy, updates and rollback, licensing, privacy and legal documentation, support, controlled beta, and evidence-based pricing and monetization. [Commercial readiness](../future-product/COMMERCIAL_READINESS.md)

## Mission 013 roadmap continuity

Optional ChatGPT integration remains a future product decision alongside local AI and OpenAI API research. Mobile feasibility will assess platform media APIs, local storage, background transfer rules, accessibility and licensing before any product scope or implementation. All existing product work retains its gated sequencing.

## Mission 014 product roadmap inventory

| Category | Planned capabilities and order |
| --- | --- |
| **Core Studio** | Non-destructive editing and project recovery first. Multi-clip timeline, ordering, trim and split follow. Add multiple audio tracks, transitions, captions, text overlays, templates, export presets, batch processing and Smart Clips on the versioned timeline. |
| **XEN Media Library** | A local-first organizer for large approved personal collections, including short Grok-generated videos if authorized separately. Plan bulk import, SQLite metadata and thumbnails, incremental scanning, bounded background recovery, format and duration filters, preview, tags, collections and drag-and-drop to Studio. Add visual analysis, transcription, searchable descriptions, descriptive display names, duplicate detection and similarity search after indexing is reliable. Physical rename requires separate explicit approval and an undo plan. Preserve originals and measure large-library performance. |
| **XEN Voice** | Local voice generation, management and previews, offline-capable engines, narration and timeline integration. Evaluate optional cloud voices after licensing and consent controls. |
| **AI and automation** | Optional OpenAI API, local models, scene detection, transcription, media understanding, clip selection, captions, creator assistance, image generation and MCP connectors. Plan scoped user-authorized automation with privacy, cost controls, review and cancellation. |
| **Publishing and creator workflow** | Export profiles, platform formats, aspect ratios, metadata assistance, batch exports and repeatable workflows. Evaluate authorized publishing integrations only after permission, content review and destination checks. |
| **Platform engineering** | Windows ARM64 first, Windows x64 later, installer/signing, authenticated updates, backup and recovery, isolation, diagnostics, accessibility, performance and offline operation. Evaluate optional cloud services and mobile feasibility against actual workloads. |
| **Commercial plans** | Product identity, branding, website and domain; free and paid edition research, licensing, Stripe, optional Supabase and Vercel, GitHub release workflows, onboarding, support and documentation. Use competitor, pricing and customer research after extended owner use. Gate private beta, marketing, distribution and commercial release on product and operational evidence. |

[Prioritized product execution](PRODUCT_EXECUTION_PLAN.md) · [Engineering qualification](RELEASE_BLOCKERS.md)


## Mission 018 voice and Media Library continuity

Carry forward the optional native stock-voice benchmark, modular local and cloud provider contract, asset-level licensing and consent, long-form evaluation, and separate transcription and captioning lane. Keep non-destructive incremental Media Library indexing, approved Grok samples, thumbnails, searchable metadata, reattachment, and recoverable background work in the roadmap. Existing distribution and commercial milestones remain open. [Voice research](XEN_VOICE_TECHNOLOGY_RESEARCH.md) · [Creator handoff](CREATOR_EXPERIENCE_NEXT_PHASE.md)


## Mission 020 desktop and platform continuity

Keep the existing Home, Download, Studio, Settings and Help workspaces. Consider Projects and Media Library only after their real workflows are available. Knowledge, Code, Bots, Skills, Workflows and Connectors remain product discovery. Preserve the opt-in Media Library roadmap for bulk import, local indexing, duration, previews, thumbnails, search, tags, collections, descriptive names, duplicate detection, optional AI descriptions and transcription, including separate permission for Grok fixtures. Preserve natural local and optional cloud narration, voice selection and previews, captions, timeline audio, and the eventual XEN Voice integration. Narrator remains the accessibility system. [Voice benchmark](XEN_VOICE_ARM64_BENCHMARK.md)

The proposed Windows installer, signed update service, optional identity, role-based administration, billing and support remain phased work with separate launch gates. [Windows architecture](XEN_WINDOWS_INSTALLATION_UPDATES.md) · [Identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md)

## Mission 021 sequence

The [master requirements register](XEN_MASTER_PRODUCT_REQUIREMENTS.md) tracks Missions 022–030. The next implementation is read-only Media Library foundation. A 12-by-10-second ARM64 workload is the required larger Studio sequence benchmark. Preserve licensed voice evaluation and controlled identity provisioning.

## Mission 021B

Mission 021B adds a [Media Library readiness record](XEN_MEDIA_LIBRARY_READINESS.md) while keeping Mission 022 implementation queued. The roadmap retains library, Studio, voice, accounts, administration and commercial phases.

## Mission 026 Guardian and Motion

Near-term priorities are typed shared video/audio overlap, clear caption and narration anchor behavior, and exact project replay. Extend local diagnostics where an observed failure warrants an actionable event. Keep Motion Engine on validated original scenes and the existing project, media, clock and worker boundaries. Device and installer qualification retain independent gates. Authenticated typed MCP jobs need their own implementation and deployment authorization. [Architecture](XEN_MISSION_026_ARCHITECTURE.md) · [Research](XEN_MISSION_026_RESEARCH.md)

## Mission 026B continuity

Keep project recovery, artifact provenance and portability under the permanent Guardian policy. Extend package media coverage and custom templates under existing authorization and typed validation. Preserve the existing owner and external release gates. Local project identity may support optional authenticated workflows after separately authorized implementation. [Guardian policy](GUARDIAN_POLICY.md) · [Project architecture](XEN_MISSION_026B_ARCHITECTURE.md)

## Mission 026C handoff

Keep local audiovisual editing independent of accounts. Durable visual IDs and typed native contracts can support later identity and authorized template-gallery design. Artifact categories and dependency graphs may grow where real producers exist. Preserve separate installer, rights, human acceptance and activation gates. [Architecture and activation handoff](XEN_MISSION_026C_ARCHITECTURE.md)
