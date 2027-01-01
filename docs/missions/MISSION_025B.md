# XEN CREATOR STUDIO
# MISSION 025B
## Long-Form Transcription, Intelligent Captions, Reference Voice Curation and Professional Finishing Qualification

---

# 1. PRIMARY DIRECTIVE

Continue developing XEN Creator Studio into a professional, secure, intelligent, high-performance, local-first creative production platform.

Mission 025 established the professional finishing foundation.

The owner authorizes Mission 025B.

This is a focused implementation, reconciliation and qualification mission.

The primary objective is to remove the practical 28-second transcription limitation and establish reliable full-production transcription and caption generation.

Complete essential outstanding finishing requirements.

Complete the useful portions of the owner-supplied reference voice collection evaluation.

Preserve every verified existing capability.

Do not introduce unrelated major product features.

Do not create decorative controls or simulated functionality.

Do not begin Mission 026.

---

# 2. CURRENT DEVELOPMENT BASELINE

Project root:

`C:\Users\frank\OneDrive\Desktop\XEN-Media-Downloader`

Product:

XEN Creator Studio

Internal application identifier:

`local.xen.media-downloader`

Active installed release:

0.1.19

Latest frozen development candidate:

0.1.27

Primary engineering report:

`docs/engineering/XEN_MISSION_025_REPORT.md`

Candidate integrity manifest:

`.toolchain/mission-025/candidate/0.1.27/integrity.json`

Verified desktop screenshot:

`.toolchain/mission-025/voice-desktop-20261126-040012/vertical-caption-preview.png`

Mission 025 reported:

- Native ARM64 Whisper Tiny English recognition.
- A 16.1-second recognition fixture processed in 2.6 seconds of inference.
- Five timed segments demonstrated in a separate timestamp-enabled recognition test.
- Current recognition input limit of 28 seconds.
- Editable timed captions.
- Unicode caption editing.
- SRT import and export.
- Caption burn-in.
- Video fades and dips.
- Timed titles.
- Logo overlays.
- Horizontal, vertical and square composition.
- Exact frozen desktop replay.
- Independently verified 60-second production.
- Independently verified twelve-clip and twenty-clip 120-second productions.
- Verified frame counts and audio sample counts.
- Verified fade boundaries and logo placement.
- Preserved source hashes.
- Successful cancellation and interrupted-worker recovery.
- Preserved installed 0.1.19 and its settings.
- Preserved previous frozen candidates.

The owner-supplied voice archive contained:

- 49 original MP3-named entries.
- Two invalid tiny files.
- Two exact duplicate entries.
- 45 distinct valid recording candidates.
- 45 completely decoded recordings.
- 44 recordings with valid timed recognition segments.
- One recording requiring timing review.

The recordings and transcripts remained outside the live profile and release candidate.

Verify the underlying evidence.

Do not assume every Mission 025 requirement was completed merely because a candidate was frozen.

---

# 3. PERMANENT ENGINEERING CONTINUITY

Archive this complete mission before implementation.

Read AGENTS.md and the permanent mission archive.

Read all applicable project state, master requirements, engineering reports, decision records, architecture records, research register, verification matrix, security register, release blockers and future roadmap.

Specifically review:

- PROJECT_STATE.md
- DECISIONS.md
- README.md
- XEN_MASTER_PRODUCT_REQUIREMENTS.md
- MASTER_BACKLOG.md
- REQUIREMENTS_TRACEABILITY.md
- VERIFICATION_MATRIX.md
- SECURITY_REGISTER.md
- RESEARCH_REGISTER.md
- ARCHITECTURE_DECISIONS.md
- FUTURE_ROADMAP.md
- RELEASE_BLOCKERS.md
- XEN_MISSION_023_REPORT.md
- XEN_MISSION_024_REPORT.md
- XEN_MISSION_024B_REPORT.md
- XEN_MISSION_025_REPORT.md
- XEN_CREATIVE_KNOWLEDGE_REGISTER.md
- XEN_VOICE_TECHNOLOGY_RESEARCH.md
- XEN_VOICE_ARM64_BENCHMARK.md
- XEN_PLAYBACK_INVESTIGATION.md
- XEN_IDENTITY_ADMIN_ARCHITECTURE.md

Resolve actual file locations through the project index.

Preserve all 171 inherited requirements and every subsequently added requirement.

Preserve stable defect and requirement identifiers.

The authoritative wording of the owner's 4+15 principles remains outstanding.

Do not invent their definitions.

The absence of a requirement from this mission does not constitute its removal.

---

# 4. MISSION 025 REQUIREMENTS RECONCILIATION

Before implementing additional features, reconcile the original Mission 025 specification against actual code, tests and qualification evidence.

Create or extend a completion matrix.

For each requirement, record:

- Stable requirement identifier.
- Original requirement.
- Implementation location.
- Verification evidence.
- Current status.
- Known limitations.
- Remaining work.
- Priority.
- Responsible future mission where deferred.

Specifically reconcile:

- Local speech recognition.
- Recognition duration limits.
- Full-production transcription.
- Timestamp accuracy.
- Caption editing.
- Caption styling.
- SRT import and export.
- WebVTT support.
- Caption segmentation.
- Cross-dissolve transitions.
- Fade and dip transitions.
- Audio crossfades.
- General image overlays.
- Logo overlays.
- Text titles.
- Lower thirds.
- Closing credits.
- Safe-area guides.
- Thumbnail extraction.
- Composition preview.
- Project persistence.
- Voice archive transcription.
- Reference voice naming.
- Reference voice curation.
- Thirty-second production benchmarks.
- Sixty-second production benchmarks.
- Ninety-second production benchmarks.
- Two-minute production benchmarks.

Do not repeat completed work without justification.

Do not infer that an item is missing solely because it was omitted from the final summary.

---

# 5. MISSION PRIORITIES

## P0 — Mandatory

- Establish the cause of the 28-second recognition limit.
- Implement reliable segmented long-duration transcription.
- Restore accurate global timestamps.
- Prevent duplicate and missing boundary speech.
- Generate captions for complete productions.
- Preserve manual caption corrections.
- Verify 30, 60, 90 and 120-second workflows.
- Preserve existing production functionality.
- Maintain secure processing.
- Verify cancellation and recovery.
- Preserve project persistence.

## P1 — Essential finishing completion

- Complete reference voice evaluation and curation.
- Reconcile cross-dissolve support.
- Reconcile audio crossfade support.
- Complete essential caption styling gaps.
- Verify general image and branding overlays.
- Verify useful safe-area guides.
- Investigate recurring native picker automation failures.
- Improve preview consistency where sustainable.

## P2 — Evidence-dependent enhancements

- WebVTT.
- Thumbnail extraction.
- Additional caption presets.
- Improved speech activity detection.
- Word-level timing where genuinely supported.
- Additional qualified generative voices.
- Longer transcription scalability benchmarks.

Do not sacrifice P0 reliability to implement optional features.

---

# 6. ROOT-CAUSE ANALYSIS OF THE 28-SECOND LIMIT

Determine exactly why the current recognition workflow accepts audio streams up to 28 seconds.

Inspect:

- Frontend validation.
- Native command validation.
- Worker request schemas.
- Audio extraction.
- Audio resampling.
- Temporary file preparation.
- Recognition runtime.
- Model context limitations.
- Feature extraction.
- Timestamp decoding.
- Memory safeguards.
- Worker timeouts.
- Result validation.

Distinguish an intentional safety limit from an actual model or runtime limitation.

Determine whether the selected runtime already provides a supported long-form recognition mechanism.

Do not simply increase or remove the duration check.

Do not replace the current limit with another arbitrary permanent limit.

Establish a sustainable architecture with documented resource safeguards and evidence-supported production capacity.

---

# 7. LONG-FORM RECOGNITION RESEARCH

Conduct focused research using authoritative documentation and maintained repositories.

Review:

- Existing Whisper runtime documentation.
- Existing sherpa-onnx implementation where applicable.
- whisper.cpp long-form recognition approaches.
- Whisper model context behavior.
- Speech activity detection.
- Audio segmentation.
- Overlapping recognition windows.
- Timestamp reconciliation.
- Boundary deduplication.
- Long-form speech recognition failure modes.

Evaluate whether the current engine can be extended without introducing another runtime.

Prefer the existing qualified model and runtime where technically suitable.

Document:

- Source.
- Date.
- Relevant implementation details.
- License.
- ARM64 compatibility.
- Security implications.
- Performance implications.
- Selected approach.
- Rejected alternatives.

Do not introduce unnecessary model downloads.

---

# 8. SEGMENTED TRANSCRIPTION ARCHITECTURE

Implement or adopt a supported bounded long-form recognition pipeline.

A proposed architecture is:

```text
Authorized audio source
        |
Audio preparation
        |
Speech-aware segmentation
        |
Bounded recognition windows
        |
Recognition results
        |
Boundary reconciliation
        |
Global timestamp restoration
        |
Validation
        |
Editable transcript and captions
```

Evaluate this architecture against the actual runtime.

Support:

- Short audio.
- Multiple recognition windows.
- Silence.
- Speech crossing window boundaries.
- Long uninterrupted speech.
- Multiple speech regions.
- Final partial windows.
- Cancellation.
- Partial failures.
- Resource limits.

Use bounded audio buffers.

Do not load unnecessarily large decoded audio files into the frontend.

Do not launch an unbounded number of recognition workers.

Preserve future support for additional recognition engines.

---

# 9. AUDIO PREPARATION

Use authorized audio sources only.

Support appropriate transcription inputs:

- Audio files.
- Video files.
- Selected video clips.
- Original video audio.
- Narration tracks.
- Complete mixed-production audio.

Use the existing isolated audio processing architecture.

Prepare the audio format required by the selected recognition model.

Verify:

- Sample rate.
- Channel conversion.
- Duration.
- Sample count.
- Timeline offset.
- Source identity.
- Complete decoding.

Do not modify original media.

Do not silently discard audio channels without a documented recognition preparation policy.

Do not require a full final video export merely to transcribe production audio.

Reuse the existing audio mixing engine where appropriate.

---

# 10. SPEECH ACTIVITY AND WINDOW MANAGEMENT

Evaluate speech-aware segmentation where technically sustainable.

Investigate:

- Existing runtime segmentation capabilities.
- Energy-based silence detection.
- Voice activity detection.
- Fixed-duration windows.
- Overlapping windows.
- Adaptive boundaries.

Prefer the simplest reliable solution supported by evidence.

Do not treat quiet speech as silence automatically.

Do not discard low-volume dialogue without validation.

Preserve speech near the beginning and end of recordings.

Ensure that every required source interval is processed or explicitly classified.

Record the actual window configuration.

Window duration, overlap and silence thresholds must be justified through testing.

---

# 11. TIMESTAMP RECONCILIATION

Restore recognition timestamps to the original source or production timeline.

Use stable, validated timing representations.

For each recognized segment, maintain appropriate:

- Window identifier.
- Local start time.
- Local end time.
- Source offset.
- Global start time.
- Global end time.
- Recognized text.
- Recognition uncertainty where supported.

Validate:

- Nonnegative timestamps.
- Valid segment duration.
- Chronological ordering.
- Source duration bounds.
- Timeline duration bounds.
- Overlap behavior.
- Final segment placement.

Do not accumulate floating-point timing drift across recognition windows.

Do not fabricate word-level timestamps from segment-level recognition.

---

# 12. BOUNDARY RECONCILIATION

Prevent duplicated or omitted speech where recognition windows overlap.

Evaluate appropriate reconciliation methods using:

- Timestamp overlap.
- Text similarity.
- Token alignment where supported.
- Boundary confidence.
- Speech continuity.

Preserve intentional repeated phrases.

Do not remove legitimate repetition merely because the same words occur near a boundary.

Do not silently concatenate incompatible partial sentences.

Use controlled fixtures containing:

- Words crossing window boundaries.
- Repeated phrases.
- Rapid speech.
- Long sentences.
- Pauses.
- Quiet speech.
- Speech immediately before and after silence.

Record known limitations.

Do not claim perfect transcription.

---

# 13. FULL-PRODUCTION TRANSCRIPTION

Implement a functional workflow for complete production audio.

Allow the user to select an appropriate source:

- Original video audio.
- Selected clip audio.
- Narration only.
- Mixed production audio.

Clearly identify the selected source.

Respect the actual edited timeline.

Account for:

- Video trims.
- Video splits.
- Reordered clips.
- Original audio mute.
- Narration placement.
- Music.
- Effects.
- Transition timing.
- Silent intervals.

Do not transcribe removed portions of source clips.

Do not automatically transcribe every Library asset.

Do not send production audio to external services.

---

# 14. TRANSCRIPTION JOB MANAGEMENT

Implement a bounded recognition job lifecycle.

Appropriate states include:

- Queued.
- Preparing audio.
- Segmenting.
- Initializing model.
- Recognizing.
- Reconciling.
- Validating.
- Completed.
- Canceling.
- Canceled.
- Failed.

Report actual processed windows or processed audio duration where available.

Do not fabricate progress percentages.

Do not fabricate estimated completion times.

Prevent accidental duplicate jobs.

Support meaningful cancellation.

Ensure partial failures cannot silently become completed transcripts.

Evaluate whether completed windows can be reused safely after interruption.

Any resumable state must preserve source identity and configuration integrity.

---

# 15. AUTOMATIC CAPTION GENERATION

Convert verified transcription segments into editable timeline captions.

Support:

- Full-production caption generation.
- Selected-interval caption generation.
- Caption text editing.
- Timing adjustment.
- Caption splitting.
- Caption merging where supported.
- Caption removal.
- Undo.
- Redo.
- Preview.
- Export.

Preserve user corrections.

Do not silently replace manually edited captions during retranscription.

Provide explicit behavior for:

- Replace existing generated captions.
- Add new captions.
- Preserve existing manual captions.

Prevent invalid overlapping captions where the selected caption model does not support them.

Maintain source provenance.

---

# 16. CAPTION READABILITY AND SEGMENTATION

Evaluate practical caption segmentation.

Consider:

- Speech timing.
- Sentence boundaries.
- Phrase boundaries.
- Reading speed.
- Line length.
- Number of lines.
- Available composition width.
- Vertical and horizontal formats.

Use configurable or documented defaults.

Do not impose universal reading-speed assumptions on every language or audience.

Preserve the original transcript separately from presentation-oriented caption segmentation.

Do not silently rewrite the meaning of spoken content.

Evaluate readability for:

- Educational content.
- Story narration.
- Documentary narration.
- Conversational speech.
- Comedy dialogue.

Do not claim speaker identification unless implemented and verified.

---

# 17. CAPTION TIMING AND EDITING CONSISTENCY

Define caption behavior when the timeline changes.

Evaluate:

- Video trimming.
- Video splitting.
- Clip reordering.
- Clip removal.
- Transition insertion.
- Narration movement.
- Narration replacement.
- Production duration changes.

Determine whether captions are:

- Timeline-anchored.
- Source-anchored.
- Narration-anchored.
- Explicitly detached.

Avoid ambiguous behavior.

Do not silently associate captions with incorrect speech.

Where automatic remapping is not reliable, clearly indicate that captions require review.

Preserve undo and redo.

Verify save and reopen.

---

# 18. CAPTION STYLING COMPLETION

Reconcile existing caption styling capabilities.

Complete essential missing controls where justified:

- Font.
- Font size.
- Text color.
- Background.
- Outline.
- Shadow.
- Alignment.
- Position.
- Opacity.
- Line wrapping.

Use legally suitable fonts.

Preserve Unicode support.

Verify actual font rendering.

Evaluate useful presets such as:

- Clean.
- Bold short-form.
- Documentary.
- Educational.
- Minimal.

These are proposed preset categories.

Do not create a large preset collection without practical value.

Ensure preview and export use equivalent styling semantics.

---

# 19. SUBTITLE INTEROPERABILITY

Preserve verified SRT import and export.

Test:

- Unicode.
- Multiline captions.
- Long captions.
- Invalid timestamps.
- Overlapping cues.
- Empty cues.
- Malformed files.
- Large files.
- Round-trip timing.

Evaluate WebVTT support.

Implement it if sustainable within the mission.

Do not introduce executable markup.

Preserve original subtitle files.

Distinguish external subtitle export from burned-in captions.

Do not claim selectable embedded subtitles unless verified.

---

# 20. OWNER-SUPPLIED VOICE COLLECTION CONTINUITY

Review the existing archive audit and hash-linked review manifest.

Original supplied archive:

`list of voices(20261126-043411).zip`

Do not unnecessarily re-extract or reprocess recordings that already have valid evidence.

Verify:

- Original archive integrity.
- 49-entry inventory.
- Two invalid tiny entries.
- Two exact duplicate entries.
- 45 distinct valid recordings.
- Complete decoding of the 45 recordings.
- Existing timed transcripts for 44 recordings.
- Remaining timing-review case.

Preserve original files.

Do not modify the original ZIP.

Do not search unrelated personal directories.

Do not upload recordings or transcripts.

---

# 21. OUTSTANDING VOICE TIMING REVIEW

Investigate the one recording that did not produce valid timed segments.

Determine whether the issue involves:

- Audio duration.
- Recognition window limitations.
- Silence.
- Invalid timestamps.
- Unsupported content.
- Runtime behavior.
- Result validation.
- Audio preparation.

Reprocess the recording using the qualified long-form recognition pipeline where appropriate.

Do not force a successful classification.

If the recording remains unsuitable, document the evidence and retain it outside the recommended reference collection.

Do not delete the original recording.

---

# 22. VOICE TRANSCRIPT CONTENT REVIEW

Review the available transcripts.

Identify recordings containing:

- Incomplete sentences.
- Repeated words.
- Unintelligible speech.
- Promotional messages.
- Spoken service branding.
- Personal information.
- Background conversations.
- Unexpected content.
- Content unsuitable for a general-purpose preview library.

Preserve original transcripts.

Flag uncertain recognition results.

Do not silently rewrite what a recording says.

Where human listening is necessary, classify the recording as requiring review.

Do not invent speaker identities or personal characteristics.

---

# 23. REFERENCE VOICE QUALITY EVALUATION

Evaluate the 45 distinct recordings using available technical evidence.

Measure where appropriate:

- Duration.
- Complete decode.
- Sample rate.
- Channel count.
- Peak amplitude.
- Loudness.
- Clipping.
- Silence distribution.
- Abrupt boundaries.
- Noise indicators.
- Distortion indicators.
- Exact duplicate status.

Evaluate subjective characteristics only where genuine listening evidence exists:

- Naturalness.
- Intelligibility.
- Articulation.
- Cadence.
- Tonal consistency.
- Emotional delivery.
- Storytelling suitability.
- Listening fatigue.

Distinguish objective technical measurements from subjective quality.

Do not fabricate listening results.

Prepare a concise comparison package for outstanding human review.

---

# 24. XEN REFERENCE VOICE NAMING AND CURATION

Establish a curated reference collection where justified.

Use stable internal identifiers.

Maintain original filename and hash mappings.

Possible descriptive display names include:

- XEN Reference — Documentary.
- XEN Reference — Conversational.
- XEN Reference — Educational.
- XEN Reference — Storytelling.
- XEN Reference — Energetic.
- XEN Reference — Calm.
- XEN Reference — Dramatic.

These are examples only.

Assign descriptive names based on actual supported evidence.

If subjective characteristics remain unverified, use neutral identifiers until listening review is complete.

Classify each recording:

- Recommended reference.
- Alternative reference.
- Duplicate.
- Requires listening review.
- Requires transcript review.
- Technically unsuitable.
- Content unsuitable.
- Rights unverified.

Quality is more important than quantity.

Do not enforce an arbitrary minimum or maximum voice count.

The owner authorizes excluding unsuitable samples from the curated collection.

This does not authorize deleting original files.

---

# 25. REFERENCE VOICE LIBRARY GOVERNANCE

Maintain a strict distinction between:

### Generative voices

Qualified speech synthesis engines that generate new speech.

### Reference voices

Recorded samples used for comparison and evaluation.

### Recorded audio assets

Existing recordings that may be used in productions where appropriate rights exist.

Do not represent MP3 recordings as generative models.

Do not create unsupported Generate controls.

Do not clone voices.

Do not train voice models.

Do not imitate identifiable individuals.

Do not bundle recordings or transcripts with a commercial installer unless rights have been established.

If the reference collection provides insufficient product value, retain it as engineering evaluation material rather than expanding the application interface unnecessarily.

---

# 26. EXISTING GENERATIVE VOICE CONTINUITY

Preserve the verified Piper LJSpeech implementation.

Review outstanding requirements from Mission 024B.

Reconcile:

- Kokoro research.
- Kokoro compatibility.
- Kokoro benchmark evidence.
- Runtime selection.
- Additional voice candidates.
- Model and voice licensing.
- Voice engine extensibility.
- Offline generation.
- Subjective naturalness evaluation.

Do not repeat completed research without justification.

Do not classify Piper as the best available engine without comparative evidence.

Evaluate additional qualified voices only where bounded and technically justified.

Do not make new generative voice integration a blocker for long-form transcription.

Preserve future XEN Voice integration requirements.

---

# 27. TRANSITION REQUIREMENTS RECONCILIATION

Review existing Mission 025 transition implementation.

Establish exactly which transitions are functional.

Preserve verified:

- Hard cuts.
- Fades.
- Dips.

Determine the current status of:

- Cross dissolve.
- Fade from black.
- Fade to black.
- Dip to white.
- Audio crossfade.
- Other previously proposed transitions.

Evaluate actual bundled FFmpeg capabilities.

Do not expose unsupported transitions.

Prioritize cross dissolve where sustainable.

Do not add a large transition collection merely to increase feature count.

---

# 28. CROSS-DISSOLVE ARCHITECTURE

If cross dissolve remains unimplemented, investigate a reliable implementation.

Evaluate:

- Adjacent clip handles.
- Transition overlap.
- Normalized frame rates.
- Source dimensions.
- Source trim ranges.
- Transition duration.
- Original audio behavior.
- Timeline duration.
- Preview.
- Final rendering.

Define explicit timing semantics.

Do not silently shorten or extend a production.

Show the resulting duration accurately.

Prevent transitions longer than available source media.

Preserve caption, narration and overlay synchronization.

Test representative frames throughout the transition.

If implementation would destabilize the verified timeline, document the precise architectural blocker rather than introducing unreliable behavior.

---

# 29. AUDIO CROSSFADE

Evaluate audio crossfade for adjacent original video audio where appropriate.

Preserve independent narration, music and effects tracks.

Do not automatically fade unrelated audio tracks.

Verify:

- Overlap duration.
- Gain curves.
- Expected audio levels.
- Silence.
- Source trimming.
- Audio sample alignment.
- Cancellation.
- Export behavior.

Avoid duplicated audio.

Avoid unexpected volume increases.

Do not claim audio crossfade support unless actual output verification passes.

---

# 30. OVERLAYS AND BRANDING RECONCILIATION

Preserve existing verified logo overlays and timed titles.

Reconcile:

- General image overlays.
- Transparent PNG.
- JPEG.
- Position.
- Scale.
- Opacity.
- Timing.
- Layer order.
- Corner placement.
- Lower thirds.
- Opening titles.
- Closing titles.
- Credits.

Complete essential missing controls where justified.

Do not create separate redundant systems for logos and general images if the existing architecture can support both.

Preserve original image assets.

Do not add mandatory XEN watermarks.

Do not bundle unlicensed third-party logos.

---

# 31. PRODUCTION SAFE AREAS

Evaluate and implement useful composition guides where missing.

Support appropriate:

- General title-safe areas.
- Caption-safe areas.
- Vertical composition guides.
- Branding placement guides.

Guides must not appear in exported video unless explicitly added as production content.

Verify behavior across:

- 9:16.
- 16:9.
- 1:1.

Do not claim that a general safe-area guide guarantees compliance with every social platform.

Use current official platform documentation before introducing platform-specific guides.

Preserve future template-based branding.

---

# 32. THUMBNAIL EXTRACTION

Reconcile the thumbnail frame extraction requirement.

If not already implemented, evaluate a bounded functional workflow.

Allow the user to select a frame from:

- Authorized source media.
- Current production composition.

Verify actual frame timing.

Export an appropriate image.

Preserve source media.

Where supported, distinguish source-only extraction from composed-frame extraction containing captions and overlays.

Do not introduce a complete thumbnail design system during this mission.

---

# 33. COMPOSITION PREVIEW CONSISTENCY

Review existing preview behavior.

Verify:

- Captions.
- Titles.
- Logos.
- Image overlays.
- Fades.
- Dips.
- Cross dissolve where implemented.
- Original audio.
- Narration.
- Music.
- Effects.

Preserve the coherent timeline clock.

Investigate significant preview/export discrepancies.

Do not require complete final export for ordinary editing preview.

Preserve bounded adaptive preparation.

Do not generate unnecessary proxies.

Do not simulate playback by advancing the playhead while media is stalled.

Do not claim seamless playback without evidence.

---

# 34. REQUIRED TRANSCRIPTION BENCHMARKS

Use original controlled speech fixtures.

Include known ground-truth transcripts where available.

## Benchmark A — Short baseline

Repeat an equivalent short recognition workload to establish comparable behavior.

## Benchmark B — Thirty seconds

Verify complete transcription beyond the previous 28-second limit.

## Benchmark C — Sixty seconds

Verify multiple recognition windows and global timestamps.

## Benchmark D — Ninety seconds

Verify ordering, boundaries and complete caption generation.

## Benchmark E — One hundred twenty seconds

Verify full-production transcription and editable captions.

## Benchmark F — Five minutes

Evaluate bounded longer-duration recognition.

## Benchmark G — Ten minutes

Evaluate scalability if resource conditions permit.

## Benchmark H — Boundary stress test

Include speech crossing recognition windows, intentional repeated phrases, quiet speech, pauses and final partial windows.

## Benchmark I — Mixed production audio

Evaluate narration with music and effects.

## Benchmark J — Cancellation and interruption

Verify safe cancellation, cleanup and restart behavior.

The five-minute and ten-minute benchmarks are engineering evaluations.

Do not advertise these durations as qualified production limits unless the evidence supports that claim.

---

# 35. TRANSCRIPTION QUALITY MEASUREMENT

Measure:

- Total source duration.
- Audio preparation time.
- Model initialization time.
- Recognition inference time.
- Reconciliation time.
- Total elapsed time.
- Real-time factor.
- Peak process-tree memory.
- CPU utilization.
- Temporary storage.
- Recognition window count.
- Valid segment count.
- Cancellation latency.

Evaluate accuracy using known transcripts.

Where appropriate, calculate:

- Word error rate.
- Character error rate.
- Insertions.
- Deletions.
- Substitutions.
- Boundary duplication.
- Boundary omissions.
- Segment timing error.

Distinguish transcript accuracy from timestamp accuracy.

Do not use the original 2.6-second inference measurement as an end-to-end benchmark.

Do not compare incompatible workloads without qualification.

---

# 36. REQUIRED CREATOR PRODUCTION BENCHMARKS

Use disposable generated media and original narration scripts.

## Production A — Three 10-second clips

Create an exact 30-second baseline production.

Include:

- Narration.
- Automatic captions.
- Music.
- Logo overlay.
- Timed title.
- Vertical output.

## Production B — Five 6-second clips

Create an exact 30-second baseline production.

Verify the same essential finishing capabilities.

## Production C — Six 10-second clips

Create a 60-second production with automatic captions and mixed audio.

## Production D — Nine 10-second clips

Create a 90-second production with automatic captions, branding and titles.

## Production E — Twelve 10-second clips

Create an exact 120-second baseline production.

Include generated narration, automatic captions, music, effects and branding.

## Production F — Twenty 6-second clips

Create an exact 120-second baseline production.

Verify the complete finishing workflow.

## Production G — Transition composition

Verify cross dissolve where implemented, fades, dips and appropriate audio behavior.

Report actual expected duration if overlap-based transitions change total duration.

## Production H — Project persistence

Save, close, reopen, edit and export a finished captioned production.

## Production I — Aspect ratios

Verify horizontal, vertical and square outputs.

Preserve source hashes throughout.

---

# 37. INDEPENDENT OUTPUT VERIFICATION

Use FFprobe, complete decoding and independent frame/audio analysis.

Verify:

- Expected duration.
- Actual duration.
- Frame count.
- Audio sample count.
- Resolution.
- Aspect ratio.
- Codec.
- Audio sample rate.
- Channel layout.
- Clip order.
- Caption timing.
- Caption visibility.
- Title placement.
- Logo placement.
- Overlay timing.
- Transition boundaries.
- Audio markers.
- Expected silence.
- Source integrity.

For exact baseline productions at 30 fps and 48 kHz, nominal expectations are:

| Duration | Video frames | Audio samples per channel |
|---|---:|---:|
| 30 seconds | 900 | 1,440,000 |
| 60 seconds | 1,800 | 2,880,000 |
| 90 seconds | 2,700 | 4,320,000 |
| 120 seconds | 3,600 | 5,760,000 |

Account for documented codec and container timing behavior.

Define justified tolerances.

Inspect frames before, during and after caption intervals.

Inspect frames around transition boundaries.

Do not treat successful FFmpeg exit status as sufficient proof.

---

# 38. PERFORMANCE AND RESOURCE MANAGEMENT

Use the Surface Pro X as the current qualification platform.

Measure:

- Recognition initialization.
- Recognition throughput.
- Long-form memory behavior.
- Caption generation.
- Timeline responsiveness.
- Preview startup.
- Seeking.
- Transition processing.
- Export duration.
- CPU utilization.
- Peak process-tree memory.
- Temporary storage.
- Worker count.
- Cancellation latency.

Evaluate concurrent:

- Transcription.
- Voice generation.
- Library indexing.
- Waveform generation.
- Download.
- Preview.
- Export.

Use bounded scheduling.

Prioritize interactive operations.

Avoid repeated model initialization where safe reuse is supported.

Do not retain unnecessary model memory indefinitely.

Do not introduce persistent system services.

Do not assume workstation-level resources.

---

# 39. MODEL ACQUISITION GOVERNANCE

Reuse the existing qualified recognition model and runtime wherever practical.

If additional free assets are genuinely required, preserve the established controlled acquisition policy.

Before acquisition, establish:

- Official source.
- Exact version.
- Expected download size.
- Expanded storage.
- Architecture.
- Integrity verification.
- Runtime license.
- Model license.
- Commercial restrictions.
- Redistribution restrictions.

Use the established conservative acquisition limits:

- Maximum additional aggregate download: 1 GiB.
- Maximum additional expanded storage: 3 GiB.

Do not interpret these limits as a target to consume.

Prefer no additional downloads where existing assets are sufficient.

No paid services.

No paid APIs.

No arbitrary remote scripts.

No unverified executable payloads.

No driver, firmware, registry or Windows security changes.

---

# 40. NATIVE PICKER ROOT-CAUSE INVESTIGATION

The native picker qualification gap has recurred across multiple missions.

Conduct a bounded investigation.

Determine whether the failure belongs to:

- Application behavior.
- Native dialog ownership.
- Windows window activation.
- Focus management.
- Automation harness.
- Test timing.
- Process isolation.
- Window enumeration.

Capture relevant diagnostic evidence.

Verify actual selection and cancellation where possible.

Do not treat preloaded profiles or direct test injection as successful native picker acceptance.

Do not weaken authorization boundaries.

Do not repeatedly perform the same unsuccessful automation approach without new evidence.

If physical owner interaction remains necessary, document the exact minimal action and expected result.

---

# 41. AUDIO ENDPOINT AND PLAYBACK CONTINUITY

Preserve the historical Qualcomm Aqstic audio stall investigation.

The underlying issue remains unresolved.

Distinguish:

- Valid decoded audio.
- Playback progression.
- Audio render-clock progression.
- Human-audible output.
- Measured audiovisual synchronization.

Perform bounded relevant checks.

Preserve mixed playback.

Do not silently mute audio.

Do not modify drivers, firmware, registry or Windows audio services.

Do not claim permanent resolution from isolated successful samples.

Preserve outstanding human listening and full-sequence playback verification.

---

# 42. SECURITY AND PRIVACY

Update the threat model for long-form transcription and finishing.

Evaluate:

- Oversized audio.
- Malformed media.
- Resource exhaustion.
- Unbounded recognition windows.
- Malformed recognition results.
- Timestamp overflow.
- Invalid subtitle content.
- Unsafe text rendering.
- Untrusted images.
- Font vulnerabilities.
- Source substitution.
- Unauthorized paths.
- Command injection.
- Filter graph injection.
- Cache poisoning.
- Private transcripts.
- Temporary-file exposure.
- Unexpected network activity.
- Unsafe output publication.

Preserve AppContainer isolation.

Use least privilege.

Do not upload recordings, scripts, transcripts or media.

Do not weaken existing security boundaries.

---

# 43. WINDOWS SECURITY PROMPT CONTINUITY

Preserve XEN-LIB-004.

The historical Windows Security prompt remains unattributed.

Ordinary startup samples previously showed no listening socket.

Instrumented QA previously showed an explicit WebView2 loopback listener.

This does not establish the historical prompt's cause.

Monitor relevant recurrence.

Distinguish ordinary application behavior from development instrumentation.

Do not introduce unnecessary local servers.

Do not disable Windows Firewall.

Do not create firewall exceptions.

Do not approve unsolicited inbound access.

Preserve the release blocker until supported closure evidence exists.

---

# 44. RECOVERY AND WATCHDOGS

Evaluate bounded watchdogs for:

- Audio preparation.
- Recognition initialization.
- Recognition windows.
- Timestamp reconciliation.
- Transcript validation.
- Caption generation.
- Preview preparation.
- Transition rendering.
- Final export.
- Project save.
- Worker termination.

Test controlled interruption at appropriate checkpoints.

Verify:

- No corrupted completed transcript.
- No invalid completed caption timeline.
- No corrupted completed production.
- No unintended source modification.
- No duplicate publication.
- No orphaned workers.
- No invalid project state.
- Recoverable temporary files.
- Correct restart behavior.

Do not introduce unnecessary scheduled tasks.

Do not claim power-loss qualification from ordinary process termination tests.

---

# 45. ACCESSIBILITY AND WORKSPACE QUALITY

Preserve:

- Light theme.
- Dark theme.
- Auto theme.
- Native Windows menus.
- Visible focus.
- Logical focus order.
- Accessible control names.
- Keyboard navigation.
- Reduced motion.
- Appropriate forced-color behavior.

Evaluate accessibility of:

- Transcription source selection.
- Transcription progress.
- Cancellation.
- Caption editing.
- Caption timing.
- Transition controls.
- Overlay controls.
- Export.
- Error feedback.

Preserve compact workspace design.

Do not allow new controls to unnecessarily consume the editing area.

Preserve outstanding physical keyboard, touch and action-specific Narrator verification.

Do not fabricate human verification.

---

# 46. PROJECT SCHEMA AND PERSISTENCE

Review the actual current project schema.

Introduce a new schema only when justified.

Preserve:

- Video clips.
- Audio tracks.
- Generated narration.
- Captions.
- Transitions.
- Titles.
- Image overlays.
- Composition settings.
- Source references.
- Clip identities.
- Undo and redo.
- Relinking.
- Atomic save.
- Recovery.

Evaluate durable transcription provenance.

Preserve manually corrected captions.

Test historical project migration using disposable copies.

Reject malformed or unsupported future schemas safely.

Prevent older releases from silently corrupting newer projects.

---

# 47. PREPARE MISSION 026 ARCHITECTURE

Prepare the next phase without implementing it.

Mission 026 will establish professional projects, artifacts, reusable templates and repeatable production workflows.

Document architectural requirements for:

- Project dashboard.
- Recent projects.
- Project search.
- Project duplication.
- Project organization.
- Project metadata.
- Project templates.
- Reusable branding.
- Caption presets.
- Voice presets.
- Audio presets.
- Export presets.
- Production artifacts.
- Generated narration artifacts.
- Transcript artifacts.
- Subtitle artifacts.
- Thumbnail artifacts.
- Project version history.
- Recovery snapshots.
- Project portability.
- Missing asset handling.

Preserve future template categories such as:

- Three-clip 30-second production.
- Five-clip 30-second production.
- Sixty-second narrated production.
- Ninety-second story production.
- Two-minute cinematic production.
- Educational production.
- Comedy production.
- Documentary production.
- Branded short-form production.

These are future proposed templates.

Do not create fake template functionality.

Do not begin Mission 026.

---

# 48. CREATIVE INTELLIGENCE CONTINUITY

Read the existing creative knowledge register.

Preserve useful general concepts extracted from the owner-supplied Grok-class research.

Maintain future requirements for:

- Narrative intelligence.
- Cinematic intelligence.
- Audio intelligence.
- Production intelligence.
- Scene planning.
- Visual continuity.
- Character continuity.
- Editing rhythm.
- Narration timing.
- Caption presentation.
- Intelligent branding.
- Automated production workflows.

Do not execute the experimental video-model repository.

Do not train a frontier-scale model.

Do not claim access to proprietary Grok technology.

Do not represent future intelligence capabilities as implemented.

---

# 49. GLOBAL PRODUCT CONTINUITY

Preserve all existing and future requirements covering:

- Projects.
- Artifacts.
- Templates.
- Knowledge.
- Code.
- Bots.
- Skills.
- Workflows.
- Connectors.
- Plugins.
- Chats and tasks.
- Search.
- Permissions.
- Intelligent automation.
- Local and optional external AI engines.

Preserve authentication and account management requirements.

Preserve the designated sole initial Super Admin identity:

`maksimumgreenelectronics@gmail.com`

Never grant administrative privileges solely through matching an email address.

Require verified ownership, secure one-time provisioning, immutable identity, strong MFA, server-side authorization, audited privileged operations and secure recovery.

Preserve comprehensive legitimate platform administration.

Preserve local-first usability without mandatory accounts.

Do not implement unrelated authentication or administration systems during Mission 025B.

---

# 50. BUILD AND RELEASE ENGINEERING

Use an isolated development branch.

Preserve installed 0.1.19.

Preserve frozen 0.1.27 and all historical candidates.

Verify existing integrity manifests.

Assign a new version only when justified by application changes.

Expected next candidate:

0.1.28, subject to actual repository history.

Do not reuse an assigned version.

Run applicable:

- Aggregate Check.
- Rust formatting.
- TypeScript checks.
- Rust unit tests.
- Integration tests.
- AppContainer boundary tests.
- Worker lifecycle tests.
- Recovery tests.
- Download regressions.
- Media Library regressions.
- Studio timeline regressions.
- Audio mixing regressions.
- Voice generation regressions.
- Recognition tests.
- Long-form transcription tests.
- Caption tests.
- Subtitle interoperability tests.
- Transition tests.
- Overlay tests.
- Project migration tests.
- Security tests.
- Performance benchmarks.

Build Windows ARM64.

Package:

- Portable candidate.
- Installer.
- Integrity manifest.
- Release notes.
- Known limitations.
- Model dependency instructions.
- Licensing notices.
- Recovery instructions.

Verify executable architecture.

Verify exact artifact hashes.

Freeze the exact candidate.

Test the exact frozen executable.

Do not substitute another binary after qualification.

Do not replace installed 0.1.19.

---

# 51. RELEASE GOVERNANCE

Maintain separate classifications:

- Development readiness.
- Release-candidate readiness.
- Local activation readiness.
- Public distribution readiness.
- Production readiness.

Preserve outstanding gates:

- Historical Windows Security prompt attribution.
- Independent ARM64 installer qualification.
- Exact installer upgrade.
- Rollback.
- Native picker acceptance.
- Human voice listening.
- Human-audible playback.
- Measured A/V synchronization.
- Full-sequence playback.
- Physical accessibility.
- Action-specific Narrator verification.
- Commercial voice redistribution review.
- Authenticode.
- Production update infrastructure.
- Commercial legal review.
- Authoritative 4+15 principles.

Independent installer qualification remains deferred.

Do not create Windows accounts.

Do not request credentials.

Do not publish or activate a new release without authorization.

---

# 52. AUTONOMOUS EXECUTION

Proceed autonomously within established boundaries.

Authorized activities include:

- Project research.
- Requirements reconciliation.
- Local implementation.
- Controlled free model acquisition within stated limits.
- Existing voice archive review.
- Local transcription.
- Non-destructive voice curation.
- Disposable fixture creation.
- Builds.
- Benchmarks.
- Security testing.
- Recovery testing.
- Regression testing.
- Documentation.
- Candidate packaging.

Separate authorization remains required for:

- Downloads exceeding stated limits.
- Paid services.
- External API costs.
- Voice cloning or training.
- Access to unselected personal media.
- Access to unrelated private repositories.
- External transmission of recordings or transcripts.
- Commercial redistribution of unqualified voice assets.
- Windows account creation.
- Significant operating-system changes.
- Driver or firmware changes.
- External publication.
- Production infrastructure.
- Replacing the active installation.
- Deleting original owner data.
- Removing recovery artifacts.

Complete all independent authorized work before requesting owner involvement.

Do not stop unnecessarily for routine engineering decisions.

If an optional feature is blocked, continue essential independent work.

Do not conceal mandatory failures.

---

# 53. CONTEXT AND EXECUTION RECOVERY

The previous Codex execution encountered a usage-limit interruption.

Maintain durable checkpoints throughout this mission.

After each meaningful implementation phase, update:

- PROJECT_STATE.md.
- Mission execution status.
- Completed requirements.
- Pending requirements.
- Changed files.
- Test results.
- Current blockers.
- Next executable action.
- Relevant evidence paths.

Preserve reproducible commands.

Do not rely solely on conversation context.

If execution is interrupted by a usage limit, context compaction or application restart, the next session must be able to resume from the last verified checkpoint.

Do not restart completed phases unnecessarily.

Do not mark unfinished work complete.

Do not freeze a candidate before the required qualification evidence is available.

---

# 54. REQUIRED FINAL REPORT

Return a comprehensive A–Z qualification report.

A. Executive summary.

B. Mission archive and requirements continuity.

C. Installed and frozen release integrity.

D. Mission 025 completion matrix.

E. Root cause of the 28-second recognition limitation.

F. Long-form recognition architecture.

G. Audio preparation and recognition window management.

H. Boundary reconciliation and global timestamps.

I. Full-production transcription.

J. Automatic caption generation and editing.

K. Caption readability, styling and interoperability.

L. Reference voice archive reconciliation.

M. Outstanding voice timing review.

N. Voice transcript review, naming and curation.

O. Existing generative voice and Kokoro reconciliation.

P. Transition and audio crossfade qualification.

Q. Overlay, branding and safe-area qualification.

R. Thirty-second, sixty-second and ninety-second productions.

S. Twelve-clip and twenty-clip 120-second productions.

T. Five-minute and ten-minute recognition evaluations.

U. Independent output verification.

V. Performance and resource consumption.

W. Native picker, playback and accessibility.

X. Security, recovery and existing regressions.

Y. Frozen ARM64 candidate and exact hashes.

Z. Remaining blockers and Mission 026 readiness.

Include:

- Actual screenshots.
- Actual benchmark measurements.
- Actual transcription accuracy results.
- Actual timing measurements.
- Voice curation manifest.
- Source integrity evidence.
- Security evidence.
- Recovery evidence.
- Exact artifact hashes.
- Known limitations.
- Remaining owner actions.
- Mission 026 architectural handoff.

Use accurate statuses:

- VERIFIED.
- PARTIALLY VERIFIED.
- FAILED.
- NOT TESTED.
- DEFERRED.
- BLOCKED.
- AWAITING OWNER AUTHORIZATION.

Do not fabricate evidence.

---

# 55. DEFINITION OF DONE

Mission 025B core implementation is complete when:

- Existing releases remain protected.
- Inherited requirements remain preserved.
- Mission 025 requirements have been reconciled.
- The 28-second limitation has been accurately investigated.
- Reliable full-production transcription works beyond 28 seconds.
- Recognition windows preserve correct global timing.
- Boundary duplication and omission behavior have been tested.
- Automatic editable captions work for complete 30-second productions.
- Automatic editable captions work for complete 60-second productions.
- Automatic editable captions work for complete 90-second productions.
- Automatic editable captions work for complete 120-second productions.
- Manual caption corrections remain protected.
- Required production benchmarks have been independently verified.
- The reference voice collection has been appropriately reconciled and curated.
- Essential finishing gaps have been completed or accurately classified.
- Source files remain unchanged.
- Project persistence remains reliable.
- Cancellation and recovery remain reliable.
- Existing security boundaries remain intact.
- Applicable regressions pass.
- One justified ARM64 development candidate is frozen.
- Mission 026 has a documented architectural handoff.

Long-form transcription is mandatory for declaring the core mission complete.

Do not declare success merely because a longer audio file was accepted.

If a mandatory requirement remains blocked, report the exact blocker.

Subjective voice quality, commercial redistribution rights and independent human qualification must remain accurately classified.

Do not create endless additional candidates solely because external qualification remains deferred.

Do not begin Mission 026.

---

# FINAL EXECUTION DIRECTIVE

Preserve the working application.

Reconcile previous requirements.

Investigate the actual recognition limitation.

Build sustainable long-form transcription.

Preserve speech across recognition boundaries.

Restore accurate global timestamps.

Generate complete editable captions.

Protect manual corrections.

Finish useful reference voice curation.

Preserve original recordings.

Complete essential professional finishing capabilities.

Verify complete creator productions.

Protect private media.

Maintain secure processing.

Measure actual ARM64 performance.

Verify cancellation and recovery.

Maintain durable execution checkpoints.

Preserve permanent engineering continuity.

Prepare the projects, templates and artifacts phase.

**Research. Reconcile. Segment. Recognize. Align. Caption. Curate. Compose. Render. Secure. Measure. Verify. Preserve. Stop.**

BEGIN MISSION 025B NOW.