# Commercial readiness

Research reviewed November 21, 2026. Distribution and pricing require separate approval. No store submission, account setup or payments were part of this mission.

## Distribution

Offer signed native Windows ARM64 and x64 releases only after independently verifying each architecture, including bundled tools and WebView2 on clean machines. A portable ZIP suits internal testing. Evaluate signed installers or the Microsoft Store for ordinary users. Test install, uninstall, upgrades, preservation of project data and clean rollback. Sign application and installer, timestamp signatures, and document publisher and digest verification. SmartScreen reputation takes additional evidence and signing alone does not guarantee warning-free downloads. [Microsoft SmartScreen reputation guidance](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation) · [Microsoft package signing](https://learn.microsoft.com/windows/msix/package/signing-package-overview)

Keep update signatures and Windows code signing separate, use HTTPS with immutable channel metadata, protect release keys, preserve a known-good rollback and rehearse update failures. Test a signed internal channel first. Independently exercise ARM64 and x64 installers before widening that channel. [Tauri distribution](https://v2.tauri.app/distribute/) · [Tauri updater](https://v2.tauri.app/plugin/updater/)

## Licensing and compliance

Inventory exact versions, sources, configure flags, linked libraries, license texts and generated notices for all shipped files. The current FFmpeg build uses libx264 and GPL-enabled flags. Review the applicable GPL compliance route, corresponding-source offer and build reproducibility with counsel. Inspect yt-dlp's packaged dependencies as well as core license and do the same for Deno, Tauri, fonts and assets. Have counsel review H.264/AAC distribution and codec patents, territorial rules, media rights, platform terms, privacy and voice-weight/voice-output rights. Provide a privacy notice, data deletion workflow, refund terms, support route and guidance on downloading authorized media before release. [FFmpeg legal guidance](https://www.ffmpeg.org/legal.html) · [yt-dlp licensing](https://github.com/yt-dlp/yt-dlp#license)

## Pricing hypotheses

| Model | Hypothesis and operating implications |
| --- | --- |
| One-time purchase or paid major upgrades | A local-first app and predictable ownership align. Budget for recurring compatibility support, transparent upgrade terms, refunds and offline activation recovery. |
| Free core with paid professional tools | Existing acquisition workflows remain accessible. Test whether templates, presets or batch finishing create enough value to justify entitlement complexity. |
| Subscription | Requires credible recurring value and predictable service. Recurring billing, cancellations and support increase overhead. |
| Optional paid cloud services | Consider only after clear demand, explicit opt-in, published costs and retention controls. Local editing and ordinary exports should remain available offline. |

Sequence the decision from personal production use to a small controlled creator beta, feedback, pricing interviews and willingness-to-pay tests, then security/licensing review and a release decision. Track repeat use, successful export rate and support time. Price, willingness to pay and market size remain unknown.
