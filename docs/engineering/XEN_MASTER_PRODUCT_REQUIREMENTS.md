# XEN Master Product Requirements

This register reconciles accessible Missions 001–021 evidence. The [stable backlog](MASTER_BACKLOG.md), [traceability](REQUIREMENTS_TRACEABILITY.md) and [verification matrix](VERIFICATION_MATRIX.md) form part of this inventory. Preserve their stable IDs, evidence and open issues. The exact authoritative text and numbering of the 4+15 principles were not located in local records. Preserve the documented engineering, accessibility, security and local-first practices in [AGENTS.md](../../AGENTS.md). Unavailable chats have no verification status.

Implementation and verification are independent. PARTIALLY VERIFIED reflects incomplete qualification. NOT APPLICABLE is used for future work before implementation. Architecture documents and benchmark plans do not implement features.

## REL

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-REL-001 | Inventory active use | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Reconfirm modern taskbar and pin behavior only with owner involvement. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-002 | Launch frozen 0.1.16 in AppContainer | 021 §3–14,22–23 | IMPLEMENTED | VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Preserve the isolated walkthrough and both frozen hashes. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-003 | Owner walkthrough and actual human evidence | 021 §3–14,22–23 | IN DEVELOPMENT | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Await owner feedback and action-specific audible or physical input evidence. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-004 | Resolve formatting debt | 021 §3–14,22–23 | IMPLEMENTED | VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Retain the isolated formatting diff and aggregate Check. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-005 | Per-user ARM64 installation and verified tools | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Qualify the production-identity installer under a separate standard Windows profile before promotion. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-006 | Installed branding | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Candidate setup artwork and pilot window, native Help/About and shortcut icons verified. Public release shell evidence remains open. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-007 | Stable production shortcut | 021 §3–14,22–23 | IN DEVELOPMENT | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | The two development launch paths passed. Create the primary production launch path after approval. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-008 | Legacy settings history and project compatibility | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Pilot migration, raw settings hash, history and exact legacy-project desktop replay passed. Live migration remains gated. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-009 | Updates UI and native Help menu | 021 §3–14,22–23 | IMPLEMENTED | VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Keep the production-unavailable state until a production channel is qualified. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-010 | Version-bound signed local update | 021 §3–14,22–23 | IMPLEMENTED | VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | The exact signed local installer upgraded and restarted. Public signing and transport are future requirements. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-011 | Negative update tests | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | The negative replay and capacity unit test passed. Mid-write interruption and actual full-disk scenarios are open. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-012 | Backup and rollback | 021 §3–14,22–23 | IMPLEMENTED | VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Preserve the exact pilot restore evidence. Production rollback still requires qualification before live migration. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-013 | Appearance and accessibility | 021 §3–14,22–23 | IMPLEMENTED | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Preserve exact theme tests and native menus. Actual OS appearance, action-specific speech and physical input remain open. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |
| XEN-MR-REL-014 | Exact freeze and promotion gates | 021 §3–14,22–23 | IN DEVELOPMENT | PARTIALLY VERIFIED | Windows ARM64, WebView2, exact artifacts | Distinct pilot identity, approved promotion, scoped data | Keep exact hashes, production-identity install and owner authorization gates. | 021 | [Record](XEN_WINDOWS_INSTALLATION_UPDATES.md) |

## INFO

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-INFO-001 | Terms | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-002 | Privacy | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-003 | Security | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-004 | User Agreement | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-005 | Cookies or local-storage disclosure | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-006 | About | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-007 | Help | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-008 | Download and installation guidance | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |
| XEN-MR-INFO-009 | Third-party notices | 021 §15 | IMPLEMENTED | PARTIALLY VERIFIED | Help and About | Drafts require legal review | Compare package notices and drafts | 021 / 030 | [Record](XEN_LEGAL_AND_PRODUCT_DRAFTS.md) |

## LIB

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-LIB-001 | Bulk import | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-002 | Local indexing | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-003 | Thumbnail generation | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-004 | Metadata extraction | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-005 | Duration | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-006 | Resolution | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-007 | Search | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-008 | Filters | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-009 | Tags | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-010 | Collections | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-011 | Descriptive display names | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-012 | Duplicate detection | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-013 | AI visual descriptions | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-014 | Optional transcription | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-015 | Preview | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-016 | Studio integration | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-017 | Incremental scanning | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-018 | Safe relinking | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-019 | Background processing | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-LIB-020 | Large-library performance | 021 §16 | DEFERRED | NOT APPLICABLE | Local catalog, scoped worker and source picker | Read-only originals and scoped access | Use disposable fixtures before a read-only owner sample | 022 | [Record](FUTURE_ROADMAP.md) |

## EDIT

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-EDIT-001 | Continuous sequence playback | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-002 | Full editing timeline | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-003 | Drag-and-drop editing | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-004 | Clip splitting | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-005 | Clip duplication | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-006 | Multiple audio tracks | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-007 | Music | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-008 | Voiceovers | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-009 | Audio mixing | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-010 | Volume controls | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-011 | Captions | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-012 | Transcription | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-013 | Text overlays | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-014 | Transitions | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-015 | Export presets | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-016 | Templates | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-017 | Batch production | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-018 | Larger sequences | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify 12 × 10-second inputs and a 120-second output, including staging space, memory, handles, cancellation and output verification. | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-019 | Aspect-ratio presets | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-020 | Portrait and landscape output | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |
| XEN-MR-EDIT-021 | Creator workflow automation | 021 §17 | DEFERRED | NOT APPLICABLE | Sequence schema and isolated render graph | Bound staging and preserve publication semantics | Qualify timing, compatibility and cancellation | 023 / 025 / 026 / 029 | [Record](CREATOR_EXPERIENCE_NEXT_PHASE.md) |

## VOICE

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-VOICE-001 | Local text-to-speech | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-002 | Natural narration | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-003 | Voice selection | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-004 | Voice previews | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-005 | WAV generation | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-006 | Voiceover placement | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-007 | Audio tracks | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-008 | Narration timing | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-009 | Captions | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-010 | Transcription | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-011 | Optional cloud providers | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |
| XEN-MR-VOICE-012 | Existing XEN Voice technology reuse | 021 §18 | DEFERRED | NOT APPLICABLE | Licensed models and ARM64 benchmarks | Local by default, cloud opt-in | Measure performance and expressiveness | 024 / 025 | [Record](XEN_VOICE_ARM64_BENCHMARK.md) |

## ACCOUNT

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-ACCOUNT-001 | Sign up | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-002 | Sign in | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-003 | Sign out | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-004 | Email verification | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-005 | Forgot password | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-006 | Password reset | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-007 | Account profiles | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-008 | Account management | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-009 | MFA | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-010 | Session management | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-011 | Device revocation | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-012 | Account recovery | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-013 | Data export | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ACCOUNT-014 | Account deletion | 021 §19 | DEFERRED | NOT APPLICABLE | Server identity and connected service design | Keep local editing and downloading account-free | Design and qualify connected identity | 027 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |

## ADMIN

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-ADMIN-001 | Initial sole owner Super Admin | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-002 | Users | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-003 | Roles | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-004 | Permissions | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-005 | Authentication | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-006 | Sessions | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-007 | Application settings | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-008 | Releases | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-009 | Update channels | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-010 | Feature flags | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-011 | Security events | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-012 | Audit logs | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-013 | System health | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-014 | Background jobs | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-015 | Connectors | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-016 | Workflows | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-017 | Bots | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-018 | Skills | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-019 | Platform-owned content | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-020 | Templates | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-021 | Support | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-022 | Feedback | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-023 | Billing | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-024 | Subscriptions | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-025 | Licensing | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-026 | Entitlements | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-027 | Usage | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |
| XEN-MR-ADMIN-028 | Operational recovery | 021 §19 | DEFERRED | NOT APPLICABLE | Verified owner, immutable identity and strong MFA | One-time provisioning, no email-only grant or private local file access | Enforce audited server authorization | 028 / 030 | [Record](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |

## WORK

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-WORK-001 | Projects | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-002 | Media Library | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-003 | Knowledge | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-004 | Code | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-005 | Bots | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-006 | Skills | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-007 | Workflows | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-008 | Connectors | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-009 | Plugins | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-010 | Artifacts | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-011 | Chats and tasks | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-012 | Search | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-013 | New | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-014 | View all | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-015 | Switch artifact | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-016 | Last updated | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-017 | Copy link | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-018 | Export | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-019 | Open chat | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-020 | Pop out | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-021 | Open in web | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-022 | Pin | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-023 | Rename | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-024 | Duplicate | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-025 | Move to | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-026 | Refresh | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-027 | Permissions | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-028 | Give feedback | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-029 | Delete | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-WORK-030 | Multiple selection | 021 §20 | DEFERRED | NOT APPLICABLE | Real creator workflows and supported targets | Scoped permissions and private files | Map each control to a real workflow | 022 / 026–029 | [Record](FUTURE_ROADMAP.md) |

## SHELL

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-SHELL-001 | Download Studio Settings Help | 021 §20 | IMPLEMENTED | PARTIALLY VERIFIED | Windows shell and preferences | Location requires opt-in | Verify installed UI and physical access | 021 / future | [Record](VERIFICATION_MATRIX.md) |
| XEN-MR-SHELL-002 | Native File Edit View Tools Window Help menus | 021 §20 | IMPLEMENTED | PARTIALLY VERIFIED | Windows shell and preferences | Location requires opt-in | Verify installed UI and physical access | 021 / future | [Record](VERIFICATION_MATRIX.md) |
| XEN-MR-SHELL-003 | Accurate local date and time | 021 §20 | IMPLEMENTED | PARTIALLY VERIFIED | Windows shell and preferences | Location requires opt-in | Verify installed UI and physical access | 021 / future | [Record](VERIFICATION_MATRIX.md) |
| XEN-MR-SHELL-004 | Optional location | 021 §20 | DEFERRED | NOT APPLICABLE | Windows shell and preferences | Location requires opt-in | Verify installed UI and physical access | 021 / future | [Record](VERIFICATION_MATRIX.md) |

## SEC

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-SEC-001 | AppContainer isolation | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-002 | Operation-scoped source grants | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-003 | Worker containment | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-004 | Network restrictions | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-005 | Atomic project saves | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-006 | Settings integrity | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-007 | Recovery journals | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-008 | No-overwrite publication | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-009 | Cancellation isolation | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-010 | Source integrity | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-011 | Download history | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-012 | Secure application updates | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |
| XEN-MR-SEC-013 | Least-privilege access | 021 §21 | IMPLEMENTED | PARTIALLY VERIFIED | Runtime grants, journals and workers | Least privilege and explicit authorization | Replay exact candidate and retain unresolved issues | 021 onward | [Record](SECURITY_REGISTER.md) |

## COMM

| ID | Requirement | Original source | Implementation | Verification | Dependencies | Security | Outstanding work | Phase | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| XEN-MR-COMM-001 | Licensing | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-COMM-002 | Windows x64 | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-COMM-003 | Production signing | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-COMM-004 | Distribution | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-COMM-005 | Website | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |
| XEN-MR-COMM-006 | Customer validation | 021 §24 | DEFERRED | NOT APPLICABLE | Legal review and Windows ARM64 and x64 | Separate signing identity and secure distribution | Qualify commercial prerequisites | 030 | [Record](FUTURE_ROADMAP.md) |

## Sequence capacity and voice

Eight clips is the current protective implementation ceiling. The broker stages bounded, checked snapshots per source. Export renders normalized segments before assembly and verification. Qualify sequence ordering, memory, handles, staging and output disk space, cancellation, grant boundaries, source integrity, audio and schema compatibility before increasing it. Preserve Kokoro-82M, sherpa-onnx Windows ARM64, licensed Piper and Whisper in the benchmark. Windows Narrator remains an accessibility feature. The owner’s personal collection requires explicit folder authorization.

## Mission roadmap

### Mission 021

Windows installation, secure updates, release qualification, and application lifecycle.

### Mission 022

Functional Media Library foundation, bulk import, local indexing, thumbnails, search, and non-destructive organization.

### Mission 023

Advanced Studio timeline, larger sequences, continuous playback, splitting, and improved editing.

### Mission 024

Natural voice benchmarking, local TTS, voiceovers, and audio integration.

### Mission 025

Captions, transcription, overlays, transitions, and advanced production capabilities.

### Mission 026

Project management, artifacts, search, templates, and contextual workspace actions.

### Mission 027

Secure authentication, account profiles, account recovery, and connected-service identity.

### Mission 028

Comprehensive Super Admin and platform administration.

### Mission 029

Skills, bots, workflows, connectors, and creator automation.

### Mission 030

Commercial qualification, licensing, Windows x64, production signing, distribution, website, and customer validation.


## Mission 021B

The 171 stable inventory rows and previous evidence remain preserved. Mission 021B extends local qualification evidence for XEN-MR-REL-005 through XEN-MR-REL-014 with the [Windows runbook](XEN_WINDOWS_INSTALLATION_UPDATES.md) and retains the [Media Library readiness record](XEN_MEDIA_LIBRARY_READINESS.md). The exact authoritative text of the 4+15 principles is still pending.

## Mission 021C

Mission 021C retains all 171 stable rows. The [local activation and migration record](XEN_WINDOWS_INSTALLATION_UPDATES.md) adds evidence for XEN-MR-REL-005/007/008/012/014. The [outstanding verification register](XEN_021C_OUTSTANDING_VERIFICATION.md) keeps the audio, external account, accessibility, production and 4+15 gaps individually attributable.

## Mission 022 continuity amendment

The 171 inherited requirements remain in force. The table adds obligations from the attached amendment. The separate full Mission 022 execution prompt remains pending.

| ID | Requirement | Evidence and phase |
| --- | --- | --- |
| XEN-CONT-002 | Carry forward all applicable requirements, boundaries, criteria, decisions, defects and verification until expressly superseded. Retain prior artifacts and stable IDs. | Documented in AGENTS.md and this inventory. Ongoing. |
| XEN-LIB-001 | Provide a functional, secure, persistent, non-destructive catalog and scoped Studio handoff for explicitly approved local sources. | First implementation in the separate 0.1.20 line. See Media Library readiness for verification. |
| XEN-PLAY-002 | Verify startup, continuous video, audible audio on functioning endpoints, A/V synchronization, pause and resume, seeking, timeline scrubbing, clip transitions, multi-clip sequence playback, trimmed playback, volume, mute and unmute, cancellation, error recovery, repeated playback without resource leaks, and shutdown during playback. Apply where relevant to Studio and Library. | Open. Use separate evidence for video-only, audio-enabled, and export tests. Track the endpoint failure under XEN-PLAY-001. |
| XEN-OPS-001 | Evaluate watchdogs for indexing, storage, thumbnails, workers, downloads, exports, playback, background jobs, resource consumption, startup, shutdown, recovery, and future integrations. Bound recovery and report failures. | Initial assessment in Media Library readiness. Keep open on supported-hardware verification. |
| XEN-REL-005 | Report local activation, development, release-candidate, public distribution, and production readiness separately. Retain independent standard-account qualification, Authenticode, production updater, commercial legal, physical input, and action-specific audible accessibility gates. | Ongoing. Local activation applies to the verified installed 0.1.19. |
| XEN-CONT-003 | Record every failure with a stable ID, reproducible evidence, status, investigated hypotheses, risk, corrective action, acceptance, verification procedure and planned phase. | Ongoing. Use the stable backlog and linked investigation records. |

## Mission 022B supplement

The [79-row completion matrix](XEN_MISSION_022_COMPLETION_MATRIX.md) adds stable evidence and acceptance IDs for Library functionality and exact release qualification. Existing requirements remain in force. Keep the original standalone Mission 022 prompt and authoritative 4+15 source as separate open requirements. Reconcile them when supplied. The [022B report](XEN_MISSION_022B_REPORT.md) distinguishes actual media processing, synthetic indexing, ordinary frozen desktop use, and the remaining installer and production gates.

## Mission 022C consolidated instruction

The [archived controlling instruction](../missions/MISSION_022C.md) supersedes the absence of the standalone Mission 022 text as an execution prerequisite. The historical absence and owner 4+15 gap remain. All 171 rows and the 79 previous Library IDs continue alongside 23 new scoped acceptance IDs. [Catalog acceptance](XEN_MISSION_022_COMPLETION_MATRIX.md)

## Mission 022D

All 171 inherited rows and subsequently assigned IDs remain in the requirements and completion records. The 022C source archive matched its original attachment and 022D is archived verbatim. The authoritative owner 4+15 principles are still outstanding under XEN-CONT-001. [Consolidated evidence](XEN_MISSION_022D_REPORT.md) · [022D acceptance](XEN_MISSION_022_COMPLETION_MATRIX.md#mission-022d-consolidation)

## Mission 023 Studio requirements

All 171 inherited requirements and the existing Library acceptance IDs remain in force. The owner's authoritative 4+15 text remains outstanding under XEN-CONT-001. See the [archived instructions](../missions/MISSION_023.md) and [architecture and migration](XEN_MISSION_023_ARCHITECTURE.md).

| ID | Requirement |
| --- | --- |
| XEN-TL-001 | Ordered non-destructive timeline with native clip identities, integer time ranges and supported project migration. |
| XEN-TL-002 | Duration-proportional ruler and transport, clip edits, zoom, accessible keyboard alternatives and opaque Library drag. |
| XEN-TL-003 | Bounded timeline undo and redo with source authorization and accurate save state. |
| XEN-TL-004 | Trim-aware sequence playback across source boundaries, with on-demand proxies and honest stall handling. |
| XEN-TL-005 | Verified ARM64 12 × 10 second production, representative 20-clip and mixed cases, complete decode and original source integrity. |
| XEN-TL-006 | Preserve AppContainer source grants, cancel/recovery receipts, no-overwrite publication and production readiness gates. |
| XEN-TL-007 | Retain future multitrack audio, natural voices, music, captions, transitions, overlays, templates, effects and intelligent automation without introducing those runtimes here. |

## Mission 024 audio and voice requirements

All 171 inherited rows and subsequent Library and timeline requirements remain in force. The owner's authoritative 4+15 wording stays under XEN-CONT-001.

| ID | Requirement |
| --- | --- |
| XEN-AUD-001 | Persist non-destructive integer-sample audio tracks, instances, levels and source identity while preserving schemas 1–4. |
| XEN-AUD-002 | Use native audio selection or scoped Library identity for import and relink, with shared catalog metadata and no source writes. |
| XEN-AUD-003 | Support validated trims, placements, overlaps, fades, levels, mute, solo, split, remove and session history. |
| XEN-AUD-004 | Verify peak envelopes and mixed preview using bounded AppContainer work and the owned preview protocol. |
| XEN-AUD-005 | Verify synchronized file production at 30, 60 and 120 seconds and maintain staged cancellation and recovery. |
| XEN-VOICE-001 | Qualify licensed local model, voice, runtime, isolation and native ARM64 quality before integrating Voice Studio. |
| XEN-RESEARCH-001 | Preserve source provenance, licensed use, original creative taxonomy and evidence separated from unsupported claims. |

## Mission 024B voice requirements

All prior stable requirements and the separate XEN-CONT-001 owner wording gap carry forward.

| ID | Requirement |
| --- | --- |
| XEN-VOICE-002 | Verify official model and runtime pins, bounded and safe extraction, native architecture, transitive rights and model lifecycle. |
| XEN-VOICE-003 | Provide locally generated speech with truthful model status, voice and speaking-rate controls, script preservation and bounded segmentation. |
| XEN-VOICE-004 | Schedule voice work with real progress, scoped cancellation, private text handling, runtime isolation and recoverable output. |
| XEN-VOICE-005 | Independently verify staged audio, persist provenance, register generated assets in the Media Library and reuse Studio sample placement and controls. |
| XEN-VOICE-006 | Verify generated-narration production, project persistence, interruption, offline use, resource bounds, and human listening and accessibility separately. |

## Mission 025 production finishing requirements

All 171 original rows and all later stable requirements remain in force. The owner wording gap stays under XEN-CONT-001.

| ID | Requirement |
| --- | --- |
| XEN-ASR-001 | Verify acquisition, model and runtime pins, transitive rights, native ARM64 timing and isolation for local speech recognition. |
| XEN-ASR-002 | Review editable, timed recognition results before placing them as captions. Keep recognition local and recover temporary state. |
| XEN-CAP-001 | Persist stable caption IDs and millisecond timing, validate editing and subtitle exchange, and require review when edited media timing invalidates captions. |
| XEN-CAP-002 | Independently verify burned captions, styles, positions, and Unicode handling in the final composition. |
| XEN-FIN-001 | Persist and verify video transitions without shifting the shared video and audio timeline. |
| XEN-FIN-002 | Persist timed titles and source-authorized branding, and verify the same render graph in preview and export. |
| XEN-FIN-003 | Verify publication dimensions, safe areas, frame extraction and output integrity against the actual production. |
| XEN-FIN-004 | Verify migration, cancellation, recovery, source integrity, performance and independent long-production decode. |
| XEN-VOICE-007 | Audit and curate owner-authorized reference recordings in isolated local storage, with deduplication, transcripts, technical and listening evidence, and separate rights review. |

## Mission 025B long-form speech requirements

| ID | Requirement |
| --- | --- |
| XEN-ASR-003 | Prepare authorized source or production audio, verify the PCM sample clock, and process the entire covered duration with bounded, cancelable native recognition windows. |
| XEN-ASR-004 | Reconcile overlapping observations, preserve intentional repeated speech, restore global timing, and surface uncertain or unplaceable output. |
| XEN-CAP-003 | Preserve manual caption corrections, verify production provenance before placement, and require review after relevant audio or timeline changes. |
| XEN-CAP-004 | Verify caption readability controls and the same typed presentation semantics in rendered preview and export. |
| XEN-VOICE-008 | Join local voice quality evidence and review flags to the approved archive by SHA-256, preserve uncertain material and maintain separate listening and commercial-rights gates. |

## Mission 026 global engineering gates

| ID | Requirement |
| --- | --- |
| XEN-GUARD-001 | Evaluate lifecycle, data, security, accessibility, failure and recovery coverage for each app domain. Add observation or recovery only against a demonstrated gap and verified failure and resource contracts. |
| XEN-GUARD-002 | Keep the local terminal worker event stream typed, bounded and nonblocking. Preserve job ownership and data privacy when diagnostic collection fails. |
| XEN-MOTION-001 | Prove deterministic original scenes with independent output checks in isolated fixtures. Preserve the current edit timeline, source grants and supply-chain boundaries. |
| XEN-INT-001 | Require typed operations, media and project grants, authorization, job ownership, quotas and auditability before external integration. |

For significant capabilities apply the Mission 026 checklist proportionately. Cover necessity and value, architecture, security, privacy, licensing, accessibility, performance, resources, integrity, observation, bounded recovery, regression protection, maintainability, compatibility, documentation, reproducibility, rollback and release readiness. These gates supplement the existing requirements and do not assign wording to the owner's 4+15 principles. [Controlling mission](../missions/MISSION_026.md)

## Mission 026B production project intelligence

| ID | Requirement |
| --- | --- |
| XEN-PROJ-001 | Maintain a local Projects catalog with verified saved-file identity, recency, metadata and search. |
| XEN-PROJ-002 | Keep duplicates individually editable with distinct identities and retain user-owned source files. |
| XEN-PROJ-003 | Preserve atomic saves and bounded, validated history. Restore explicitly without losing the current project. |
| XEN-PROJ-004 | Provide bounded verified local project portability. Preserve native authorizations and never execute packages. |
| XEN-PROJ-005 | Detect unavailable dependencies and provide explicit, identity-checked relinking. |
| XEN-TPL-001 | Instantiate typed versioned production templates with real edit settings, clip plans and verified export. |
| XEN-TPL-002 | Reuse supported production controls and presets while preserving owner assets and optional model gates. |
| XEN-ART-001 | Retain local provenance, exact verified publication identity, lifecycle and recovery evidence for artifacts. |
| XEN-PERF-001 | Preserve representative performance baselines and explain consequential regressions before promotion. |

[Mission 026B](../missions/MISSION_026B.md) · [Permanent Guardian policy](GUARDIAN_POLICY.md)

## Mission 026C production foundations

| ID | Requirement |
| --- | --- |
| XEN-ASSET-001 | Preserve source provenance and rights, qualify each visual independently, and keep unused references outside runtime bundles. |
| XEN-CAP-001 | Describe real versioned operation contracts, typed side effects and permission requirements without conferring authority. |

Retain XEN-PROJ-004 for full audiovisual portability, XEN-PROJ-005 for scoped source reopening, XEN-TPL-002 for private-data-free reusable settings, and XEN-ART-001 for typed output identity and dependency evidence. [Mission 026C](../missions/MISSION_026C.md)
