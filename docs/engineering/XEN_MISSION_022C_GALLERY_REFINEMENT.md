# Mission 022C gallery refinement and fixture isolation

## Intent and references

The owner authorized the gallery refinement during Mission 022C and deferred independent installer qualification. Existing release gates stay in force. Kdenlive’s compact Project Bin and multiple view modes informed the condensed import/search row. digiKam’s thumbnail-first center and separate album and inspector tools informed the gallery and contextual details. XEN retains its own UI and native menus. [Kdenlive Project Bin](https://docs.kdenlive.org/en/project_and_asset_management/project_bin.html) · [digiKam interface layout](https://docs.digikam.org/en/main_window/interface_layout.html)

## Fixture isolation

The observed Café clips and 短編レビュー names exist as two rows in the disposable screenshot database at `%TEMP%/XEN-mission-022c-1cdf1f81b7ae4430a24fd45cfe1f6633/profile/AppData/Local/local.xen.media-downloader/media-library.sqlite3`. That location was taken from the recorded exact replay, verified distinct from the installed app data, and queried read-only. The installed 0.1.19 app-data directory has no Library database. Its settings and executable still match their approved hashes. The staged 0.1.22 payload manifest comprises the application, four pinned tools, and three third-party notices. QA videos, catalogs, tags, and collection fixtures stay in temporary test directories. The app has English interface text and `lang="en"`. Unicode remains enabled for media paths, collection names and search.

## Changes

- Compact heading and import controls, with one search/filter and view row.
- Default thumbnail grid and a persistent compact List view.
- Collapsible library options and advanced filters, with an active indicator on the Filters button.
- A native HTML collection dialog, a compact selection bar with additional actions, and a dismissible inspector.
- Visible approved records are processed automatically in groups of up to two. Metadata and JPEGs reuse the same AppContainer pipeline, file identity check and cache limits as explicit processing. The app only admits automatic work while its worker count is idle, and the background path yields between items when a foreground worker arrives. A manual action cancels and awaits automatic work in the Library. Options persist an off switch. Failure feedback and retry use existing app events.

The automatic pass only considers the current page and tracks attempts for the session. It creates no background service, file ingestion watch, or access to unselected folders. Existing catalog upgrades retain legitimate data. A fresh catalog has no seed collections, tags, media or metadata.

## Release posture

The approval for independent installer qualification was deferred. No account or active installation change was made. Preserve 0.1.22. The 0.1.23 version is justified by the authorized UX and background-processing application changes. It does not close the independent installer gate.

## Exact 0.1.23 desktop and package verification

| Check | Evidence |
| --- | --- |
| Fresh Library | Ordinary frozen launch in a fresh disposable profile. Seven catalog tables had zero rows before import, including assets, roots, collections, memberships, thumbnails and duplicates. [Fresh Library](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-refined-empty.jpg>) |
| Automatic processing | A single generated MKV was explicitly selected using the native picker. The exact app showed pending status, then measured duration and one generated JPEG without pressing a processing button. No proxy files were created. The original source hashes matched and SQLite reported integrity ok. |
| Copied catalog | The exact executable opened a separate copy of the 0.1.22 QA catalog. Four assets, two named collections, two memberships, two digests, the custom label and both tags remained. Automatic processing generated the fourth JPEG. The original screenshot database hash remained unchanged. |
| Gallery space | Both screenshots are 1,182 × 820 with the same video selected and the inspector open. The gallery panel starts at approximately y=607 before and y=263 after, measured in the image, a 344-pixel gain. One complete asset card fit before, and all four complete cards fit after. [Before 0.1.22](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-library-restart.jpg>) · [After 0.1.23](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-refined-after.jpg>) |
| Controls | Grid and List rendered. The expanded Filters control exposed duration, file type, resolution, orientation, audio, availability, sorting and known duplicates. The Collections dialog exposed create/rename/delete and closed with Escape, restoring visible focus to its trigger. Separate narrow-width and physical input/accessibility lanes remain open. |
| Release payload | Ten executable, installer, portable and bundled resource hash entries matched. Executable architecture is ARM64 PE type 0xAA64. No known fixture collection, label or tag marker occurred in the frozen executable. The bundle includes no QA database or video. |
| Native tests | Aggregate Check passed. 39 default Rust tests passed. Isolated Studio, Download integration, recovery, worker lifecycle and AppContainer boundary suites passed. Additional native testing passed for MOV, WebM and AVI, malformed/truncated files, cancellation, and harmless metacharacters in names. The first WebM test attempt used a codec encoder that is absent from the pinned tools. The replacement used their bundled AV1 encoder, with no app or tool changes for that fixture. |

The intermittent Windows Security prompt recurred on the exact 0.1.23 copied-profile startup, whereas that version’s fresh-profile run reached the Library. No permission was granted by the implementation or QA. The prompt cleared before collection of the process snapshot, which captured outbound WebView2 TCP/443 and no listening endpoint or matching Security event. The triggering process or socket remains unattributed under XEN-LIB-004.

## Candidate hashes

- 0.1.23 setup SHA-256 `ED71C8D3E1923AAD605D7384D814E64E26FE1369EF25FC7949134B9C037F2C8A`
- 0.1.23 executable SHA-256 `6D74E6C276CB3A483B0D715C796448F5963F3C17B5E8698ACF1BFBC1FA85C791`
- Frozen payload and integrity manifest under `.toolchain/mission-022c-refinement/candidate/0.1.23`

The unsigned package is a development freeze with verified catalog and gallery paths. Exact independent installer upgrade, registered Windows artifacts, rollback, recurring-prompt attribution, and the inherited production and human-verification gates remain open. The owner expressly deferred the independent installer run. The installed 0.1.19 executable and settings match their approved hashes. Retain 0.1.20, 0.1.21, and 0.1.22 as historical freezes.
