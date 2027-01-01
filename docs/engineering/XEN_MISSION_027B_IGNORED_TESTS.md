# Mission 027B ignored-test reconciliation

The latest installed-feature ARM64 run reported 58 passed and 49 ignored by default. Six of the named ignored tests passed on separate owned ARM64 fixture replays. Three initially failed because the harness lacked the installed-feature worker flag and the frozen pinned tools. All three passed after correcting the fixture wiring. The remaining fixture and human gates are open under XEN-INT-027B-FIXTURES.

| Test | Existing ignore reason | 027B disposition |
| --- | --- | --- |
| `engine::tests::integration_dash` | requires native media tools and a local DASH server | Local-first regression. Requires the named media fixture and native tool lane |
| `engine::tests::integration_error_and_cancellation` | requires native media tools and a local DASH server | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `engine::tests::integration_ffmpeg_failure_and_mux_cancellation` | requires native media tools and a local fixture | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `engine::tests::integration_media_and_failures` | requires native media tools and a local HTTP server | Local-first regression. Requires the named media fixture and native tool lane |
| `engine::tests::integration_public` | requires public network access | Public Internet lane. Separate Download qualification |
| `process::tests::nested_child` | subprocess fixture | Child fixture. Use its controller rather than running it standalone |
| `process::tests::nested_parent` | subprocess fixture | Child fixture. Use its controller rather than running it standalone |
| `process::tests::ordinary_job_access` | subprocess fixture | Child fixture. Use its controller rather than running it standalone |
| `queue_store::tests::download_recovery_fixture` | child of the Download recovery controller | Child fixture. Use its controller rather than running it standalone |
| `queue_store::tests::integration_download_recovery_checkpoints` | requires generated media and native ARM64 tools | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::audio::native_studio_audio_formats_and_peaks` | requires native ARM64 AppContainer and pinned FFmpeg | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::audio::native_studio_audio_project_round_trip_and_muted_original` | requires native ARM64 AppContainer and pinned FFmpeg | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::captions::native_studio_caption_burn_frame_and_project_roundtrip` | requires native ARM64 AppContainer and the existing bundled FFmpeg | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::captions::native_studio_reference_voice_technical_audit` | decodes only staged Mission 025 owner-supplied references | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::catalog::tests::catalog_duplicate_edit_reopen_and_export_both` | Requires authorized synthetic video and local pinned media tools | Passed separately in the owned ARM64 fixture lane |
| `studio::isolation_qa::native_arm64_worker_isolation` | creates a temporary per-user AppContainer and exercises controlled media fixtures | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::isolation_qa::native_arm64_worker_isolation_voice_benchmark` | requires the pinned Mission 024B native voice benchmark assets | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::library::mission024_register_audio_desktop_fixture` | prepares explicitly authorized disposable desktop QA data | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::library::tests::library_crash_child` | child process for an interrupted catalog transaction | Child fixture. Use its controller rather than running it standalone |
| `studio::library::tests::migrate_actual_prior_catalog_copies` | requires verified disposable 0.1.20 and 0.1.21 catalogs | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::library::tests::native_studio_library_containers_and_invalid_media` | requires the ARM64 AppContainer worker | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::library::tests::native_studio_library_junction_and_mid_scan_cancel` | requires a generated Windows junction fixture | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::library::tests::native_studio_library_preview_and_index_scale` | requires the isolated ARM64 worker and generated Studio fixture | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::library::tests::native_studio_library_real_media_benchmark` | requires generated local footage and the AppContainer worker | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::library::tests::native_studio_library_staged_processing_benchmark` | requires isolated ARM64 media worker and generated clips | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::media::sequence_export::tests::native_studio_sequence_order_audio_and_cancellation` | requires Windows ARM64 tools and AppContainer | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::media::sequence_export::tests::native_studio_timeline_production_matrix` | benchmarks isolated production with pinned Windows ARM64 tools | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::media::tests::native_studio_image_composition` | requires the local Mission 009 fixtures and bundled ARM64 media tools | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::media::tests::native_studio_import_and_verified_export` | requires an authorized local video fixture and bundled ARM64 media tools | Passed separately in the owned ARM64 fixture lane |
| `studio::portability::tests::audiovisual_package_rebinds_audio_graphics_and_renders_the_same_frames` | Requires pinned media tools and Windows AppContainer | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::portability::tests::portable_package_round_trips_and_renders_with_verified_links` | Requires the local pinned Windows media tools and isolated worker fixture | Passed separately in the owned ARM64 fixture lane |
| `studio::recovery_qa::cancellation_during_verification_cleans_unpublished_output` | requires generated local media and installed ARM64 tools | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::recovery_qa::fixture_process` | subprocess for the deterministic Studio test controller | Child fixture. Use its controller rather than running it standalone |
| `studio::recovery_qa::process_termination_recovers_at_export_boundaries` | requires generated local media and installed ARM64 tools | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::recovery_qa::project_commit_preserves_old_or_new_valid_data` | requires generated local media and installed ARM64 tools | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::recovery_qa::sequence_interruption_recovers_before_and_after_publication` | requires isolated Windows ARM64 tools | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::stability_qa::repeated_studio_work` | requires synthetic ARM64 media fixtures | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::transcription::long_form::tests::native_long_form_timeline_durations` | uses the pinned ARM64 pack and authorized synthetic narration | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::transcription::long_form::tests::native_reference_037_timing_review` | runs only on the hash-pinned owner reference needing timing review | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::transcription::native_studio_transcribe_reference_collection` | transcribes only the hash-verified local Mission 025 reference subset | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::transcription::native_studio_whisper_timestamps_in_appcontainer` | requires the staged verified Whisper pack | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::transitions::native_studio_fades_and_publication_formats` | requires native ARM64 isolated Studio exports | Local-first regression. Requires the named media fixture and native tool lane |
| `studio::voice::tests::native_voice_studio_pack_generate_cache_cancel_and_catalog` | requires the explicitly staged pinned ARM64 voice pack | Requires pinned local assets. Prior media evidence remains baseline |
| `studio::worker::tests::worker_broker_media_and_refusals` | requires a synthetic video and native ARM64 tools | Passed separately in the owned ARM64 fixture lane |
| `studio::worker::tests::worker_cleanup_retries_after_sharing_violation` | holds a synthetic file open to force a recoverable cleanup error | Passed separately in the owned ARM64 fixture lane |
| `studio::worker::tests::worker_filesystem_boundaries` | creates owned NTFS fixtures and uses real capacity checks | Passed separately in the owned ARM64 fixture lane |
| `studio::worker::tests::worker_fixture` | requires synthetic local ARM64 input and tools | Child fixture. Use its controller rather than running it standalone |
| `studio::worker::tests::worker_integrated_access_denied` | uses the native probe through the integrated broker | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
| `studio::worker::tests::worker_interruption_reconciles` | terminates only owned fixture processes at durable worker boundaries | Security or recovery regression lane. Requires the named owned fixture and exact worker harness |
