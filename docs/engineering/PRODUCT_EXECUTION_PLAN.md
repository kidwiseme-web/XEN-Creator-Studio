# XEN product execution plan

Progress one phase at a time against [the authoritative backlog](MASTER_BACKLOG.md), [promotion gates](RELEASE_BLOCKERS.md), [UX evidence](UX_PRODUCT_AUDIT.md), and [future roadmap](FUTURE_ROADMAP.md). Early phases prioritize the owner's real work and reversible changes. Purchases, hosted services and implementation of future phases need their own authorization.

| Phase | User value and recommended sequence | Prerequisites and dependencies | Main risks and exit checks |
| --- | --- | --- | --- |
| 1 · Qualification | Repair known accessibility and recovery problems. Freeze one ARM64 package, verify all everyday paths and practice rollback. | Same-candidate Download, Studio and concurrent render, local AppContainer boundary, key accessibility, preservation records. | No critical data-loss or security defects. Record failed tests and stage-specific blockers. Demonstrate clean recovery on approved fixtures. |
| 2 · Daily creator workflow | Observe repeated authorized Download → Studio → verified export. Improve queue feedback, destination access, source reattachment and whole-project shortcuts in that order where observations justify them. | Phase 1, existing durable queue, one-clip project format, UI audit, owner workflow samples. | Avoid confusing statuses and hidden file actions. Compare completion time and interaction count with an agreed fixture. |
| 3 · Media Library | Import an authorized folder on demand, build a recoverable local SQLite index, add incremental scans/previews/search, then bring selected items into Studio. | File-ownership model, migration/backup policy, background job bounds, authorization for any real collection. | Keep originals read-only and large indexes responsive. Measure incremental scan and query latency. Require explicit confirmation and reversible mapping before physical rename. |
| 4 · Advanced Studio | Introduce clip ordering and splitting before multi-track audio, transitions, text and captions. Add templates, batch export and Smart Clips on the verified timeline. | Versioned project migrations, media identity, render fixtures, reusable presets and audio/video sync tests. | Avoid drift, damaged projects and hidden overwrites. Verify frame boundaries, sync, cancellation and rollback on long mixed-format projects. |
| 5 · Optional intelligence | Prototype local transcription and voice previews before assisted editing. Evaluate optional OpenAI API, image generation, cloud voices and MCP individually. | Offline workflow baseline, explicit consent, suitable models, tool and data access controls, cost ceilings and licensing. | Prove what data leaves the machine, support cancellation and review, and keep offline project editing usable. |
| 6 · Product validation | Observe extended owner use, prioritize repeated friction and qualify a controlled beta. Research users and competitors with explicit scope. | Private-beta gates, clean account and separate devices, verified distribution rollback, support and diagnostics. | Collect usability and reliability evidence proportionate to consent. Validate actual task success, accessibility and stability before widening distribution. |
| 7 · Commercial readiness | Establish brand and pricing evidence. Plan a website, documented onboarding, licensing, support and authenticated distribution. Evaluate Stripe, Supabase and Vercel only when justified. | Validated demand, legal and license review, signing and update ownership, privacy, commercial acceptance gates. | Protect secrets, payment data and customer media. Rehearse support, update rollback, entitlement recovery and release before any launch. |


## Mission 015 gate

0.1.11 is the Windows ARM64 development package for Phase 1. Keep promotion and the move to Phase 2 tied to the [local gate evidence](RELEASE_BLOCKERS.md). The rest of the product sequence remains in the [future roadmap](FUTURE_ROADMAP.md).


## Mission 016 continuity

Phase 1 covers Download ownership through stage allocation, publication, cleanup and repeatable restart, plus direct Narrator cancellation and Save qualification. Preserve the [future roadmap](FUTURE_ROADMAP.md) and its separate phases. The Grok media collection remains a future opt-in Media Library workload. Creator publishing remains a future workflow after local export and owner review. [Mission 016 release assessment](../RELEASE_READINESS.md)


## Mission 017 creator experience handoff

The next implementation scope starts with an end-to-end desktop workflow and an accessible visual system. The creator handoff sequences Studio, Media Library and optional intelligence after that work. Keep the [future platform inventory](FUTURE_ROADMAP.md) and external distribution gates as independent planning records. [Creator experience next phase](CREATOR_EXPERIENCE_NEXT_PHASE.md)


Phase 1's owner-local release gate passed with 0.1.13. Carry external verification and the remaining Windows access and operation-specific accessibility follow-up in the master records. Begin the next implementation mission with the desktop workflow slice described in the creator handoff.


## Mission 018 first creator slice

Implement the measured desktop workflow before expanding the editing model. The active local 0.1.13 remains available while the frozen 0.1.14 is reviewed. The next implementation phase can validate the creator path with an owner-operated keyboard and touchscreen before expanding Studio. Voice stays divided into a stock-voice benchmark, separate transcription evaluation and future Studio integration. [Creator audit](UX_PRODUCT_AUDIT.md) · [Voice research](XEN_VOICE_TECHNOLOGY_RESEARCH.md)


## Mission 019 creator foundation

0.1.15 adds ordered clips and individual preview behind the existing AppContainer development opt-in. Use the saved schema 3 sequence as the basis for the next editor increment. Before building ordered export, define a multi-input grant lifecycle, normalization settings and exact verification policy. Keep the 0.1.14 owner walkthrough and promotion decision independent. The voice comparison remains a standalone future benchmark.


## Mission 020 creator release slice

0.1.16 delivers ordered export first, then the existing Windows shell's visual identity and appearance controls. Follow the reproducible exact-package tests and preserve the local release until approval. Qualify standard-account installation and signed update staging as independent work before enabling update actions. Validate identity, roles and administrative recovery before enabling sign-in. [QA](../QA_REPORT.md) · [Windows installation](XEN_WINDOWS_INSTALLATION_UPDATES.md) · [Identity and administration](XEN_IDENTITY_ADMIN_ARCHITECTURE.md)

## Mission 021 handoff

Use the [master requirements register](XEN_MASTER_PRODUCT_REQUIREMENTS.md) and the [Windows lifecycle runbook](XEN_WINDOWS_INSTALLATION_UPDATES.md) before opening the next implementation mission. Keep local Media Library indexing non-destructive.
