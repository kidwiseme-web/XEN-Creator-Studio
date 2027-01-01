# Mission 021C playback investigation

## Measured failure

Windows 11 Home ARM64, build 26200. The Surface Qualcomm Aqstic speakers were active, the default for all three render roles, and the only active render endpoint. AudioEndpointBuilder and Audiosrv were running. The Surface Aqstic driver reported 1.0.1180.0 and the Qualcomm device driver reported 1.0.1940.0. WebView2 versions present on disk were 157.0.4341.60 and 158.0.4370.33. The active runtime version is tracked separately when measurable.

The native ARM64 WASAPI probe opened the endpoint in shared mode with the device mix format of 48 kHz, two channels and 32 bits. It queued one second of silent samples and started rendering. Across five samples with increasing QPC, the reported stream position stayed at zero and endpoint padding stayed at 48,000 frames. Clock and padding calls returned success. All three default-role probes and the explicitly enumerated endpoint reproduced the result.

The independent Windows MediaPlayer control opened each generated fixture. PCM 44.1 kHz mono, PCM 48 kHz stereo and H.264/AAC all reported zero progression. H.264 video-only advanced about 0.46 seconds. Previous frozen 0.1.17 and installed 0.1.19 WebView2 tests independently stalled near 0.02 seconds with audio enabled, advanced after muting, then stopped after enabling audio again. The verified exports contained decodable audio.

## Diagnosis and limits

The confirmed failure boundary is the sole active Windows render endpoint. Its queue does not drain even without XEN, WebView2, AppContainer, a demuxer, compressed audio or video decoding. Those elements are not necessary to reproduce the stall. The audio render failure is consistent with a clock-dependent player stopping A/V progression. The measurements do not identify whether the remaining cause is the audio engine, a signal-processing component, the driver, firmware, or the physical endpoint. Hardware acceleration, endpoint substitution and ETW provider traces were not used to infer a cause.

No application playback workaround, security relaxation, driver installation, service change, default device change, or firmware change was applied. The approved installer remained unchanged.

## Safe next experiment and acceptance

Connect a known-working USB-C audio output, note the original default, and select the new output for the controlled replay. Repeat the WASAPI clock test on each endpoint, run PCM and video-only controls, and verify audible audio and advancing video on the same output. Restore the original output selection when done. If both endpoints stall, collect scoped Microsoft audio traces with owner approval. If only the Surface endpoint stalls, use the Surface app to identify the hardware variant and compare the exact installed driver components with the appropriate Microsoft update history before proposing changes.

Keep XEN-PLAY-001 open until the chosen functioning endpoint supports repeated audible startup, continuous and synchronized A/V, pause/resume, seek/scrub, sequence transitions, trimming, volume, mute/unmute, cancellation, fault recovery, safe shutdown and stable resource use. Export decode and muted playback are separately verified behaviors.

## Primary sources

- [IAudioClock::GetPosition](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclock-getposition) describes stream-position progression after startup.
- [Rendering a stream](https://learn.microsoft.com/en-us/windows/win32/coreaudio/rendering-a-stream) defines shared render padding as queued audio frames.
- [Media Foundation presentation clock](https://learn.microsoft.com/en-us/windows/win32/medfound/presentation-clock) explains how audio rendering can drive synchronization.
- [WebView2 browser flags](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags) distinguishes diagnostic process flags from shipping configuration.
- [Surface audio troubleshooting](https://support.microsoft.com/en-us/surface/audio/troubleshoot-surface-sound-and-audio-accessories) and [Surface Pro X update history](https://support.microsoft.com/en-us/surface/updates/surface-pro-x-update-history) cover alternate outputs and supported device-specific servicing.

Sources reviewed November 24, 2026. Measurements, test source, and sanitized machine details are in .toolchain/mission-021c.

The running installed application used WebView2 158.0.4370.33. Windows 25H2 full build was 26200.9974. The recent PlaybackManager and Audio Operational samples exposed informational entries and no warning IDs in the sampled recent window. This limited sample does not establish driver health.

## Mission 022 follow-up

A read-only endpoint inventory still found one active render endpoint. The alternate-device experiment remains pending. Library preview now pauses when a visible, playing video stops progressing for roughly 4.5 seconds, reports the stall and lets the user retry explicitly. All 16 inherited playback acceptance criteria stay open until independently supported for each applicable surface. No system device, driver, service, volume or default-output configuration was changed.

## Mission 022B differential observation

The same Surface Qualcomm Aqstic speakers remained the sole active endpoint. Exact 0.1.21 Library playback of the audio-bearing fixture reached 0:08/0:08 with the player visibly unmuted. This new observation justified a single short repeat of the existing silent shared-mode WASAPI control. All three default roles and the explicitly enumerated endpoint progressed. For the explicit endpoint its clock advanced from 0 to 313,720 at a 384,000 Hz clock frequency, and render padding fell from 47,520 to 7,680 frames. This contrasts with the prior stalled-clock evidence and indicates that the failure did not reproduce in this session. The watchdog did not need to intervene. Audible output, A/V synchronization, recurrence behavior, and operation-specific Narrator acceptance remain open under XEN-PLAY-001. No alternate endpoint or system audio changes were available or used.

Evidence is under .toolchain/mission-022b/wasapi-follow-up.log.
