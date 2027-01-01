# Platform compatibility

## Mission 002 results

Tests ran on November 21, 2026 on Windows 11 ARM64 using yt-dlp 2026.10.26, release-digest-checked media tools from Mission 001, and ordinary public access. Results apply to these URLs and the tested environment.

| Platform | Test URL and authorization | Extraction and formats | Download and verification |
| --- | --- | --- | --- |
| YouTube | [Blender's official Big Buck Bunny upload](https://www.youtube.com/watch?v=aqz-KE-bpKQ). [Blender Foundation, CC BY 3.0](https://peach.blender.org/about/) | Success. 61 formats, up to 2160p, 635 seconds in metadata. | PASS. Chose separate 1080p MP4 video and M4A audio (399+258), merged to a 155,343,424-byte MP4. FFprobe read 38,074 AV1 video packets and 29,748 AAC audio packets at 1920 × 1080 and 634.624 seconds. |
| YouTube | [youtube-dl project's public test fixture](https://www.youtube.com/watch?v=BaW_jenozKc), explicitly used for download examples in the [upstream README](https://github.com/ytdl-org/youtube-dl/blob/master/README.md). | FAILED. The extractor reported “This video is unavailable.” | No media reached download. |
| YouTube Shorts | [Blender Studio's Singularity jellyfish clip](https://www.youtube.com/shorts/M_zFESTGbrs). [Singularity project, CC BY 4.0](https://studio.blender.org/projects/singularity/pages/licensing/). | Success. 116 formats, 21 seconds in metadata. The verified upload belongs to Blender Studio and identifies the Singularity project. | PASS. The initial engine test merged separate VP9 and AAC into a 1080 × 1920 MP4. FFprobe counted 503 video packets and 908 audio packets, with duration 21.083719 seconds. A separate packaged-app test passed using the new H.264 preference at 1920px frame height. |
| Facebook | No suitable authorized native video post identified. | NOT TESTED. | NOT TESTED. |
| Instagram | No suitable authorized native video post identified. | NOT TESTED. | NOT TESTED. |
| TikTok | No suitable authorized native video post identified. | NOT TESTED. | NOT TESTED. |
| X / Twitter | [NASA's Perseverance first Mars audio](https://x.com/NASAPersevere/status/1363937472971907072). [NASA original release](https://www.nasa.gov/news-release/nasas-mars-perseverance-rover-provides-front-row-seat-to-landing-first-audio-recording-of-red-planet/). | Followed the linked SoundCloud audio. Two formats, 18.064 seconds. | PASS for a linked audio file. Native X video remains unverified. FFprobe read 778 AAC packets from the complete 18.064444-second M4A. |
| Reddit | [NASA's official Perseverance landing post](https://www.reddit.com/r/space/comments/lpx9c7/perseverance_rovers_descent_and_touchdown_on_mars/). [NASA's media usage guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). | BLOCKED. The extractor reported “Account authentication is required.” | No formats or file reached verification. |
| Pinterest | No suitable authorized native video pin identified. | NOT TESTED. | NOT TESTED. |
| Direct public file | [MDN rabbit320.mp4](https://raw.githubusercontent.com/mdn/learning-area/master/accessibility/multimedia/rabbit320.mp4). [MDN provides it for tutorial downloads](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Accessibility/Multimedia). | PASS in the packaged desktop app. Title and direct media format extracted. | PASS. Complete 834,563-byte MP4, 7.800 seconds. SHA-256 matched the public file, with 234 H.264 video packets and 335 AAC audio packets. |

The platform checks used the installed downloader, the app's normal public access approach, and FFprobe. The full YouTube test used an explicit 1080p MP4 selector. Authentication, DRM, and platform access restrictions were respected.

## Mission 003 results

These runs used the public sites on November 21, 2026. PASS means the extracted 0.1.1 desktop app analyzed the source, offered selectable formats or resolutions, downloaded it, and produced a file with readable video and audio confirmed by FFprobe. Access and available formats vary by source and date.

| Platform | Authorized source | Actual result |
| --- | --- | --- |
| Facebook | [Original USGS Kilauea drone video](https://www.facebook.com/USGSVolcanoes/videos/2047215991973618/). [USGS source record](https://www.usgs.gov/media/images/usgs-uas-mission-lerz-may-27-2018-helps-prompt-and-guide-ev) and [media usage](https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits). | **PASS.** Native 1080p VP9 and AAC in MP4, 108.264 s, 3,237 video and 2,535 audio packets. |
| Facebook Reels | [NASA ISS solar array spacewalk](https://www.facebook.com/reel/1056346190744779/). [NASA event coverage](https://www.nasa.gov/blogs/spacestation/2026/11/04/astronauts-are-go-for-final-power-upgrade-spacewalk/) and [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). | **PASS.** Ten formats in metadata. Native AV1 at 1920px frame height and AAC in MP4, 23.125 s, 554 video and 545 audio packets. |
| Instagram | A separate, eligible non-Reel native video fixture was not identified. | **NOT TESTED.** |
| Instagram Reels | [NASA Artemis II original Earthset Reel](https://www.instagram.com/reel/DeTUk4sDSp-/). [NASA Artemis II footage](https://www.nasa.gov/artemis-ii-multimedia/) and [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). | **PASS.** Ten formats in metadata. Native VP9 at 1908px frame height and AAC in MP4, 43.767 s, 1,313 video and 1,028 audio packets. |
| TikTok | [NASA vacuum chamber post](https://www.tiktok.com/@nasa/video/7310845839476092206). [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). | **BLOCKED.** Ordinary metadata extraction returned “Your IP address is blocked from accessing this post.” No formats or complete file were obtained. |
| X / Twitter | [Original USGS Mauna Loa fissure 3 video](https://x.com/USGSVolcanoes/status/1600252502217211904). [USGS media usage](https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits). | **PASS.** Nine format entries in pinned-tool preflight, including native MP4s and separate HLS tracks. Packaged app selected 720p and saved native H.264 and AAC in MP4, 9.972 s, 597 video and 430 audio packets. |
| Reddit | [NASA Perseverance descent and landing](https://www.reddit.com/r/space/comments/lpx9c7/perseverance_rovers_descent_and_touchdown_on_mars/). [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). | **BLOCKED.** Pinned-tool preflight required account authentication again. No formats or complete file were obtained. |
| Pinterest | A suitable, authorized native video pin was not identified. | **NOT TESTED.** |
| YouTube | [Official Blender Big Buck Bunny](https://www.youtube.com/watch?v=aqz-KE-bpKQ), [CC BY 3.0](https://peach.blender.org/about/). | **PASS.** 40 formats displayed and thumbnail rendered. Selected 360p produced H.264 and AAC in MP4, 634.578 s, 19,037 video and 27,329 audio packets. |
| YouTube Shorts | [Blender Studio Singularity](https://www.youtube.com/shorts/M_zFESTGbrs), [CC BY 4.0](https://studio.blender.org/projects/singularity/pages/licensing/). | **PASS.** H.264 at 1920px frame height and AAC in MP4, 21.084 s, 505 video and 908 audio packets. |
| Direct public HTTPS | [MDN download link with GitHub redirect](https://github.com/mdn/learning-area/raw/refs/heads/main/accessibility/multimedia/rabbit320.mp4), [MDN tutorial](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Accessibility/Multimedia). | **PASS.** 302 redirect led to the published 834,563-byte H.264/AAC MP4. SHA-256 matched and FFmpeg decoded both streams through the end. |

The app requests neither site credentials nor a platform restriction bypass. The selected source controls available codecs. The VP9 and AV1 MP4s passed packet verification. Native Windows playback testing used the H.264/AAC sample.


## Mission 006 results · November 21, 2026

Tests used the extracted Windows ARM64 0.1.4 app, yt-dlp 2026.10.26, the normal public HTTPS proxy and no site credentials. Each exercised URL passed public URL validation before extraction. The test selected compatible MP4 at 360p for YouTube, at 720p for X, and at automatic resolution otherwise. FFprobe counted both packet streams and compared output duration with source metadata when present.

| Native category | Historical status | Mission 006 | Fixture, authorization and extraction | FFprobe or failure |
| --- | --- | --- | --- | --- |
| YouTube | Verified | VERIFIED | [Big Buck Bunny 60fps 4K - Official Blender Foundation Short Film](https://www.youtube.com/watch?v=aqz-KE-bpKQ), [CC BY 3.0](https://peach.blender.org/about/). YouTube extractor, 635 s, 40 formats. | MP4, 28,523,658 bytes, 634.578 s, H.264 360p (19,037 packets), AAC (27,329). |
| YouTube Shorts | Verified | VERIFIED | [Blender Studio Singularity jellyfish short](https://www.youtube.com/shorts/M_zFESTGbrs), [CC BY 4.0](https://studio.blender.org/projects/singularity/pages/licensing/). Title begins `https://studio.blender.org #b3d #blenderstudio #singularity`. YouTube extractor, 21 s, 26 formats. | MP4, 1,430,397 bytes, 21.177 s, H.264 640px frame height (505), AAC (456). |
| Facebook standard | Verified | VERIFIED | [USGS UAS mission in Kīlauea volcano's lower East Rift Zone](https://www.facebook.com/USGSVolcanoes/videos/2047215991973618/), [source](https://www.usgs.gov/media/images/usgs-uas-mission-lerz-may-27-2018-helps-prompt-and-guide-ev) and [rights](https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits). Facebook extractor, 108.053 s, 6 formats. | MP4, 57,468,148 bytes, 108.160 s, VP9 1080p (3,237), AAC (2,535). |
| Facebook Reels | Verified | VERIFIED | [NASA astronaut Anil Menon and CSA astronaut Joshua Kutryk install an ISS solar array](https://www.facebook.com/reel/1056346190744779/), [event](https://www.nasa.gov/blogs/spacestation/2026/11/04/astronauts-are-go-for-final-power-upgrade-spacewalk/) and [NASA guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). Facebook Reel extractor route, 23.125 s, 7 formats. | MP4, 2,605,755 bytes, 23.231 s, H.264 1280px frame height (554), AAC (545). |
| Instagram standard | Not tested | NOT TESTED | Instagram extractor present. Public research did not establish an eligible native non-Reel video. A `/p/` URL alone cannot establish the category. | No attempt. |
| Instagram Reels | Verified in Mission 003, later rate-limited | VERIFIED | [Original Artemis II Earthset Reel](https://www.instagram.com/reel/DeTUk4sDSp-/), [source](https://www.nasa.gov/artemis-ii-multimedia/) and [NASA guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). Instagram extractor title “Video by nasa”, 4 formats, duration absent. | MP4, 3,194,470 bytes, 43.829 s, H.264 1276px frame height (1,314), AAC (1,028). |
| TikTok standard | Test IP blocked | BLOCKED | [NASA vacuum chamber post](https://www.tiktok.com/@nasa/video/7310845839476092206), [NASA guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). TikTok extractor reached metadata stage. | “Your IP address is blocked from accessing this post.” No title, formats or media obtained. |
| X / Twitter native | Verified | VERIFIED | [USGS Mauna Loa fissure 3 lava channel](https://x.com/USGSVolcanoes/status/1600252502217211904), [USGS rights](https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits). Twitter extractor, 9.959 s, 7 formats. | MP4, 2,939,324 bytes, 9.972 s, H.264 720p (597), AAC (430). |
| Reddit native | Authentication required | BLOCKED | [Perseverance Rover's Descent and Touchdown on Mars](https://www.reddit.com/r/space/comments/lpx9c7/perseverance_rovers_descent_and_touchdown_on_mars/), [NASA guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/). Reddit extractor present. | “The source restricts access to this media. Try a public, unrestricted link.” No title, formats or media obtained. |
| Pinterest native video | Not tested | NOT TESTED | Pinterest extractor present. Public research did not establish both native video and permission for a fixture. | No attempt. |

### Additional services

| Service | Pinned extractor inventory | Metadata | Complete validated download |
| --- | --- | --- | --- |
| Vimeo | Vimeo | BLOCKED. The [director's Sintel upload](https://vimeo.com/59785024) returned “The web client only works when logged-in.” [Blender Studio license](https://studio.blender.org/films/sintel/) | No |
| Dailymotion | Dailymotion | NOT TESTED | NOT TESTED |
| Twitch | Streams, VODs and clips | NOT TESTED | NOT TESTED |
| SoundCloud | SoundCloud | NOT TESTED in Mission 006 | Mission 002 validated the linked NASA AAC audio |
| Bandcamp | Bandcamp | NOT TESTED | NOT TESTED |
| Streamable | Streamable | NOT TESTED | NOT TESTED |

Raw titles, available formats, duration, file sizes, stream checks and extractor messages are in `.toolchain/mission-006-qa-1795271643582/platform-results.json`. The portable app also passed the authorized direct MDN HTTPS redirect fixture.

## Mission 011 Windows ARM64

Surface Pro X, Windows 11 25H2 build 26200.9457, Visual Studio 2022 Build Tools 17.14.45, ARM64 Rust and media tools, native WebView2 host. The test AppContainer required detached console startup with brokered standard handles. The normal and AppContainer launch outcomes are recorded in the [worker isolation report](xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md). This is single-device compatibility evidence. The production package excludes the experimental route.

## Mission 012 Windows ARM64 development scope

The opt-in broker was compiled for ARM64 and exercised on a Surface Pro X with Windows 11 25H2 build 26200.9457. Native test paths exercised the actual Windows profile, ACL, launch, job and filesystem operations. The root launcher and historical archives were checked against the existing release record. Independent Windows ARM64 and x64 runs remain tracked in the [engineering backlog](engineering/MASTER_BACKLOG.md).

## Mission 013

Portable QA used Windows 11 25H2 on the existing native ARM64 Surface Pro X account, with a fresh XEN app-data directory and WebView2 profile. Revision 1 verified app startup, a synthetic Studio composition, and Download concurrency. See the [QA report](QA_REPORT.md) for revision 2 live service and desktop results. The app-data alternative leaves separate-account portability and independent hardware open.

## Mission 014 environment

0.1.10 is tested as an extracted ARM64 development package with pinned sibling tools. The extracted tests use fresh app data and WebView2 storage under the existing account. The archived 0.1.9 baseline displayed a Windows Firewall prompt after importing the synthetic clip during a separate launch. Record any prompt during clean-account replay and capture the responsible path before changing distribution guidance. No firewall rule was granted by the test. [Actual desktop observations](engineering/UX_PRODUCT_AUDIT.md) · [Standard-account procedure](engineering/HUMAN_VERIFICATION_GUIDE.md)
