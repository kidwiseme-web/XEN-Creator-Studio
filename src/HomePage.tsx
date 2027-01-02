import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { AccountSettings } from "./AccountSettings";
import { LegalTracker } from "./LegalTracker";

export type HomeRoute = "landing" | "privacy" | "terms" | "cookies" | "acceptable" | "refund" | "contact" | "about" | "account" | "legal";

type HomeWorkspace = "Download" | "Tube" | "Post" | "Projects" | "Studio" | "Media Library" | "Asset Library" | "Assistant" | "Settings" | "Help";
type Props = {
  visible: boolean;
  version: string;
  route: HomeRoute;
  onRoute: (route: HomeRoute) => void;
  onEnter: (workspace: HomeWorkspace, target?: string) => void;
};
type ProviderState = { id: string; name: string; needsKey: boolean; keyOptional: boolean; keySaved: boolean; ready: boolean };
type DashTools = { foundCount: number; total: number; detectionMs: number; ffmpegReady: boolean; whisperReady: boolean; piperReady: boolean; ollamaRunning: boolean; ollamaModel: string; tools: Array<{ id: string; name: string; found: boolean }> };
type DashProject = { name: string; clips: Array<{ id: string }>; captions: { count: number }; outputs: Array<{ id?: string }> };
type Dash = { providers: ProviderState[] | null; library: { total: number; counts: Record<string, number> } | null; tools: DashTools | null; project: DashProject | null; tubeKey: boolean | null };

type AccountSummary = { state: string; email: string | null; device?: boolean };

const REPO_URL = "https://github.com/kidwiseme-web/XEN-Creator-Studio";
const CONTACT_URL = REPO_URL + "/issues";

const docTitles: Record<Exclude<HomeRoute, "landing">, string> = {
  privacy: "Privacy Policy",
  terms: "Terms of Service",
  cookies: "Cookie Policy",
  acceptable: "Acceptable Use Policy",
  refund: "Refund and Free Software Policy",
  contact: "Contact and Support",
  about: "About XEN Creator Studio",
  account: "Your Account and Data",
  legal: "Attorney Review Checklist and Privacy Tracker",
};

async function openExternal(url: string, setNotice: (value: string) => void) {
  try {
    await invoke("open_external_link", { url });
  } catch (reason) {
    setNotice(String(reason));
  }
}

function Doc({ title, children }: { title: string; children: ReactNode }) {
  return <article className="legal-doc">
    <h2>{title}</h2>
    <p className="legal-updated">Last updated: January 2, 2027 · Version 0.21.0</p>
    <p className="legal-note"><strong>Important:</strong> This document is a detailed draft written for XEN Creator Studio. It has not been reviewed by a licensed attorney. Have a qualified lawyer in your operating state or country review and complete it (including entity name, address and governing law) before you publish or sell the app.</p>
    {children}
  </article>;
}

function ContactDoc() {
  return <Doc title="Contact and Support">
    <p>Questions about XEN Creator Studio, privacy, account deletion, or these policies can be sent through the public issue tracker for the project.</p>
    <h3>Support and privacy requests</h3>
    <ul>
      <li>Project and issue tracker: <code>{REPO_URL}/issues</code></li>
      <li>Use the issue tracker for support, bug reports, privacy questions and data deletion requests.</li>
      <li>Do not post passwords, cookies files, identity documents or private video links in a public issue.</li>
    </ul>
    <h3>Response times</h3>
    <p>We aim to answer support and privacy requests within 30 days. Account and local data deletion can be completed by you at any time in the app under Home, Your account and data.</p>
    <h3>Security reports</h3>
    <p>Report a security problem privately through the repository security page if private reporting is enabled. Include the version number, your Windows version and clear steps to reproduce the problem. Do not test against accounts or systems you do not own.</p>
  </Doc>;
}

function AboutDoc({ version, onEnter, onRoute, setNotice }: { version: string; onEnter: Props["onEnter"]; onRoute: Props["onRoute"]; setNotice: (value: string) => void }) {
  return <Doc title="About XEN Creator Studio">
    <p>XEN Creator Studio is a free desktop video toolkit for Windows. It helps creators download authorized media, edit clips, split long videos into numbered Shorts and Reels, add captions, titles and logos, and prepare posts for each platform.</p>
    <h3>Version</h3>
    <p>You are using version {version}. The app runs on this computer and keeps your media and projects on your device unless you choose a connected feature.</p>
    <h3>Free to download</h3>
    <p>XEN Creator Studio is free to download and use. There is no subscription, no paywall and no in-app purchase for the core tools. The app includes third-party tools under their own licenses; see the licenses folder in the app package and the Product notices in Help.</p>
    <div className="home-actions">
      <button type="button" className="primary" onClick={() => onEnter("Studio")}>Open Studio</button>
      <button type="button" className="secondary" onClick={() => openExternal(CONTACT_URL, setNotice)}>Open project page</button>
      <button type="button" className="secondary" onClick={() => onRoute("landing")}>Back to home</button>
    </div>
  </Doc>;
}

function LegalPages({ title, children }: { title: string; children: ReactNode }) {
  return <Doc title={title}>{children}</Doc>;
}

export function HomePage({ visible, version, route, onRoute, onEnter }: Props) {
  const [account, setAccount] = useState<AccountSummary>();
  const [dash, setDash] = useState<Dash | null>(null);
  const [notice, setNotice] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);
  const signedIn = account?.state === "signedIn";

  useEffect(() => {
    if (!visible) return;
    let live = true;
    void invoke<AccountSummary>("identity_snapshot").then(value => { if (live) setAccount(value); }).catch(() => {});
    return () => { live = false; };
  }, [visible, route]);

  useEffect(() => {
    if (!visible || route !== "landing") return;
    let live = true;
    void Promise.all([
      invoke<{ providers: ProviderState[] }>("external_media_view").catch(() => null),
      invoke<{ total: number; counts: Record<string, number> }>("asset_library_catalog").catch(() => null),
      invoke<DashTools>("tools_snapshot").catch(() => null),
      invoke<DashProject>("project_state_get").catch(() => null),
      invoke<{ keySaved: boolean }>("tube_view").catch(() => null),
    ]).then(([ext, cat, tools, project, tube]) => {
      if (!live) return;
      setDash({
        providers: ext ? ext.providers : null,
        library: cat ? { total: cat.total, counts: cat.counts } : null,
        tools: tools ?? null,
        project: project ?? null,
        tubeKey: tube ? tube.keySaved : null,
      });
    });
    return () => { live = false; };
  }, [visible, route]);

  useEffect(() => {
    if (!visible) return;
    window.scrollTo(0, 0);
    const target = rootRef.current?.querySelector<HTMLElement>("h1, h2");
    target?.focus({ preventScroll: true });
  }, [route, visible]);

  function scrollTo(id: string) {
    const node = rootRef.current?.querySelector<HTMLElement>("#" + id);
    node?.scrollIntoView?.({ behavior: "smooth", block: "start" });
    node?.focus({ preventScroll: true });
  }

  function download(asset: string) {
    void openExternal(REPO_URL + "/releases/latest/download/" + asset, setNotice);
  }

  const releaseAsset = (suffix: string) => "XEN-Creator-Studio-" + version + "-" + suffix;

  if (route !== "landing") {
    return <div className="shell-page home-page" ref={rootRef} hidden={!visible}>
      <div className="home-subnav" aria-label="Home navigation">
        <button type="button" className="secondary" onClick={() => onRoute("landing")}>← Back to home</button>
        <span>{docTitles[route]}</span>
      </div>
      {route === "legal" && <>
        <LegalPages title="Attorney Review Checklist and Privacy Tracker">
          <p>This page turns the policy drafts into a working checklist for a licensed attorney. It lists jurisdiction assumptions, open questions and the exact places in the policy pages that need confirmation. It also provides simple acceptance and privacy-request tracking stored only on this device.</p>
          <LegalTracker />
        </LegalPages>
      </>}
      {route === "privacy" && <LegalPages title="Privacy Policy">
        <p>XEN Creator Studio ("XEN", "we", "us") respects your privacy. This policy explains what information the desktop app handles, why, and the choices you have. XEN is a local-first desktop application. Most of what you do stays on your computer.</p>
        <h3>1. Information we collect</h3>
        <p><strong>Account information.</strong> If you create an account, we collect your email address, a password (stored only in hashed form by our identity provider, or on this device as a salted hash for a device account), an optional display name, and security data such as sign-in sessions and multi-factor authentication settings. Account sign-in and email verification are handled by our identity provider (Supabase) when a hosted provider is configured. A device account is stored only on this computer.</p>
        <p><strong>Local app data.</strong> The app stores on your device: download history and queue, app settings, project files, media-library index, drafts, post queue, captions, transcripts, thumbnails, previews and logs needed to run the app. This data is linked to your device profile, not to a XEN marketing profile.</p>
        <p><strong>Media and links you choose.</strong> When you analyze or download a link, the app contacts the media service at that link and sends the link and normal network request data (such as your IP address and user agent). When you import local media, the media stays local unless you export it or upload it in your browser.</p>
        <p><strong>Optional cookies file.</strong> If you choose a cookies file for a site, the app reads that file only to perform the download or sign-in check you request. It does not send the cookies to XEN.</p>
        <p><strong>Clipboard.</strong> The app reads the clipboard only when you turn on the clipboard option and choose Paste link(s).</p>
        <p><strong>Support messages.</strong> If you contact us or open an issue, we receive what you send, including your account handle and any files you attach. Please do not send sensitive personal data.</p>
        <p>We do not sell personal information. We do not use advertising identifiers, third-party analytics SDKs or cross-site tracking in the desktop app. The home page may show a simple sponsorship notice; it does not load third-party ad trackers.</p>
        <h3>2. How we use information</h3>
        <ul>
          <li>Provide the app, accounts, downloads, editing tools and exports you request.</li>
          <li>Authenticate you, protect accounts, prevent abuse and respond to support requests.</li>
          <li>Diagnose failures, verify exports and keep the app secure.</li>
          <li>Comply with law and enforce our Terms.</li>
        </ul>
        <h3>3. Legal bases (EEA, UK and similar laws)</h3>
        <p>Where the GDPR or UK GDPR applies, we rely on: performance of a contract for account and app features; legitimate interests for security, abuse prevention and product reliability; consent where you turn on an optional feature or where required; and legal obligation where applicable. You may withdraw consent at any time without affecting use of features that do not need it.</p>
        <h3>4. Sharing and processors</h3>
        <p>We share account data only with service providers that help operate the app, such as our identity provider (Supabase), hosting providers and the services you choose to contact (for example a video platform). They act under contract and only as needed. We may disclose information if the law requires it, to protect rights or safety, or in a merger or acquisition with notice where required. We do not sell your data.</p>
        <h3>5. Retention</h3>
        <p>Local data stays on your device until you delete it or uninstall the app. Account data stays while your account is open and for a short period afterward as needed for backups, fraud prevention, tax or legal records. Support messages are kept only as long as needed to resolve the request. You can delete your account in the app.</p>
        <h3>6. Security</h3>
        <p>We use technical and organizational measures designed to protect data: hashed passwords, access controls, bounded network calls, certificate validation, OS-protected credential storage where supported, and local files kept under your Windows profile. No system is perfectly secure; keep your device and account password safe.</p>
        <h3>7. Your rights and choices</h3>
        <p>Depending on where you live, you may have the right to access, correct, delete, export, restrict or object to processing of your personal data, and to appeal or complain to a regulator. You can:</p>
        <ul>
          <li>View and change your display name in Account settings.</li>
          <li>Delete your account in Home, Your account and data, or by contacting us.</li>
          <li>Delete local app data in Home, Your account and data. This removes local projects, history, settings and cached data. Downloaded videos, exported files and original media you created stay on disk and must be deleted by you if you want them removed.</li>
          <li>Clear the optional cookies file from the app folder.</li>
          <li>Sign out and revoke sessions from Account settings.</li>
        </ul>
        <p>California residents: this section describes the categories of information collected, the purposes and the entities involved, so this notice also serves as your CPRA notice at collection. We do not sell or share personal information for cross-context behavioral advertising and do not knowingly collect information from minors under 16. Do not discriminate against a user for exercising privacy rights.</p>
        <p>EEA and UK users may contact their local data protection authority. You can reach us through the contact page for any privacy request.</p>
        <h3>8. Children</h3>
        <p>The app is intended for people aged 13 and older (16 in the EEA/UK where applicable) and is not directed to children. We do not knowingly collect personal data from children. Contact us if you believe a child created an account, and we will delete it.</p>
        <h3>9. International transfers</h3>
        <p>If account services are hosted outside your country, we use appropriate safeguards such as standard contractual clauses where required. Local media does not leave your device through XEN.</p>
        <h3>10. Changes</h3>
        <p>We will post updates on this page and change the date above. If a change materially affects your rights, we will provide a clear notice where reasonably possible and, where required, ask for consent.</p>
        <h3>11. Contact</h3>
        <p>Use the Contact and Support page for privacy requests or complaints. We respond within 30 days where required by law.</p>
      </LegalPages>}
      {route === "terms" && <LegalPages title="Terms of Service">
        <p>These Terms of Service ("Terms") govern your download and use of XEN Creator Studio ("XEN", "the app", "we", "us"). By downloading, installing or using the app, you agree to these Terms. If you do not agree, do not use the app.</p>
        <h3>1. Eligibility and accounts</h3>
        <p>You must be at least 13 years old (16 where required by local law) and able to enter into a binding contract. If you use the app for a business, you confirm you may bind that business. Keep your password secure and tell us promptly about unauthorized use. You are responsible for activity through your account. Device accounts are stored locally; include them in your device security.</p>
        <h3>2. Free software license</h3>
        <p>XEN grants you a limited, non-exclusive, non-transferable, revocable license to install and use the app for personal or lawful business purposes. The app is free to download. You may not resell, rent, sublicense or misrepresent the app as your own. Third-party components (including FFmpeg, yt-dlp and Deno) are licensed under their own terms and notices, which are included in the app package. Open-source components remain governed by their licenses; nothing in these Terms limits rights you have under those licenses.</p>
        <h3>3. Your content and lawful use</h3>
        <p>You keep ownership of the videos, audio, images, text, captions, logos and projects you import or create ("Your Content"). You give XEN only the limited permission needed to process Your Content on your device and, when you choose an export or upload, to write or open the result you request. You must have the rights and permissions needed to download, edit, publish or upload Your Content. Do not use XEN to infringe copyright, trademarks, privacy or publicity rights, or to break any law. You are responsible for following the terms and rules of each platform you post to, including Facebook, YouTube, TikTok, Instagram, Threads, X, Snapchat, LinkedIn and any other service.</p>
        <h3>4. Acceptable use</h3>
        <p>You must follow the Acceptable Use Policy. Prohibited conduct includes downloading media you have no right to copy, removing watermarks or copyright notices to disguise ownership, creating unlawful, harassing, hateful or sexual content involving minors, distributing malware, bypassing access controls or payment walls, attacking XEN or its providers, or using automation in ways that violate a platform's rules. We may suspend or end access when we reasonably believe you broke these Terms or the law.</p>
        <h3>5. Third-party sites and services</h3>
        <p>The app connects to third-party sites when you ask it to analyze or download a link, check a sign-in, or open an upload page in your browser. XEN does not control those sites and is not responsible for their content, terms, availability, privacy practices or decisions. Your use of them is between you and them. XEN does not upload videos to social platforms on your behalf in this version; it copies text and opens pages in your browser.</p>
        <h3>6. No warranty</h3>
        <p>The app is provided "AS IS" and "AS AVAILABLE" to the fullest extent allowed by law. We do not promise that downloads will always work, that a platform's rules or video limits will stay the same, that media will not be lost, or that the app will be error-free. Keep backups of important media and projects. Some jurisdictions do not allow certain disclaimers, so some of this section may not apply to you.</p>
        <h3>7. Limitation of liability</h3>
        <p>To the fullest extent allowed by law, XEN and its contributors are not liable for indirect, incidental, special, consequential or punitive damages, or for lost data, lost profits, lost accounts or lost videos, even if we were told they could happen. Our total liability for any claim about the app is limited to USD 100. Nothing here limits liability that cannot legally be limited, including for death or personal injury caused by negligence, or fraud.</p>
        <h3>8. Indemnity</h3>
        <p>To the extent allowed by law, you agree to defend and indemnify XEN and its contributors from claims, damages and costs (including reasonable legal fees) arising from Your Content, your downloads or posts, or your violation of these Terms, law or third-party rights.</p>
        <h3>9. Termination</h3>
        <p>You may stop using the app at any time and delete your account and data in the app. We may suspend or end access for breach, legal risk or security reasons. Sections that by their nature should survive (such as content ownership, disclaimers, liability limits, indemnity and governing law) survive termination.</p>
        <h3>10. Dispute resolution and governing law</h3>
        <p>Please contact us first so we can try to resolve a dispute informally. If we cannot resolve it within 30 days, the dispute will be handled in the courts located in the state where the operator of XEN maintains its principal place of business, unless the law where you live requires a different forum or gives you mandatory consumer protections. These Terms are governed by the laws of that state and applicable United States federal law, without regard to conflict-of-law rules. Small claims may be filed where allowed. You may have the right to opt out of arbitration or pursue claims in court; this draft does not require arbitration.</p>
        <h3>11. Changes and general</h3>
        <p>We may update these Terms; the updated version will show a new date. Material changes will be announced in the app or on the project page where reasonably possible. Continued use after the effective date means you accept the updated Terms. If any part is unenforceable, the rest stays in effect. Failure to enforce a term is not a waiver. You may not assign these Terms without our consent; we may assign them in a merger or sale. These Terms, together with the Privacy Policy, Acceptable Use Policy and any other policy we reference, are the entire agreement about the app.</p>
      </LegalPages>}
      {route === "cookies" && <LegalPages title="Cookie Policy">
        <p>This Cookie Policy explains how XEN Creator Studio uses cookies and local storage. It applies to the desktop app and the project landing page.</p>
        <h3>1. Desktop app</h3>
        <p>The desktop app does not use advertising cookies, analytics cookies or third-party tracking cookies. It uses browser local storage inside its own WebView to remember app preferences, such as appearance, clipboard permission, saved clip ranges, post drafts, pages/channels and the post queue. You can delete this data in Home, Your account and data, or by uninstalling the app.</p>
        <h3>2. Cookies file you provide</h3>
        <p>The app does not create or read a login cookie unless you import a cookies file for a supported site. That file is stored in your app data folder and is used only for the download or sign-in check you choose. You can remove it at any time. Do not share your cookies file with anyone.</p>
        <h3>3. Web pages you open</h3>
        <p>When the app opens a platform page in your browser, that site may set cookies under its own policy. XEN does not control those cookies.</p>
        <h3>4. Landing page</h3>
        <p>The public project landing page and repository pages are hosted by GitHub and may use GitHub's own cookies as described in GitHub's privacy statement. XEN does not add tracking cookies to the landing page.</p>
        <h3>5. Changes and contact</h3>
        <p>We will update this policy if our practices change. Use the Contact page for questions.</p>
      </LegalPages>}
      {route === "acceptable" && <LegalPages title="Acceptable Use Policy">
        <p>This policy explains what you may and may not do with XEN Creator Studio. It applies to all users and is part of the Terms of Service.</p>
        <h3>1. Respect ownership and rights</h3>
        <ul>
          <li>Download, edit or publish only media you created, own, have a license to use, or are allowed to save under law (such as fair use where it applies).</li>
          <li>Do not remove a watermark, logo or copyright notice to hide who owns a work.</li>
          <li>Do not use the app to impersonate people or brands, or to post content that violates another person's privacy or publicity rights.</li>
        </ul>
        <h3>2. Follow platform rules</h3>
        <p>When you post to a platform, follow its terms, community rules and limits. Do not use XEN to evade rate limits, access controls, paywalls, or bans.</p>
        <h3>3. Keep people safe</h3>
        <p>Do not create or share unlawful content, including child sexual abuse material, terrorism content, malware, harassment, hate speech, or content that causes real harm. Do not use the app to track or expose people without their consent.</p>
        <h3>4. Do not abuse the app</h3>
        <p>Do not attack, overload, reverse engineer security features, bypass license controls, or use the app to send spam or operate botnets. Do not resell the app or claim it is your own work.</p>
        <h3>5. Reporting and enforcement</h3>
        <p>Report abuse through the Contact page. We may remove access, report illegal content to the proper authorities, and cooperate with lawful requests. If your use breaks the law, you are responsible for the consequences.</p>
      </LegalPages>}
      {route === "refund" && <LegalPages title="Refund and Free Software Policy">
        <p>XEN Creator Studio is free to download and use. The core app has no purchase price, subscription, license fee or hidden paywall.</p>
        <h3>1. No payment</h3>
        <p>Because you pay nothing to download or use XEN Creator Studio, there is nothing to refund. If a future version adds an optional paid service, its price and refund terms will be shown clearly before you pay, and this policy will be updated.</p>
        <h3>2. Optional contributions</h3>
        <p>If you choose to support the project through a voluntary donation, donations are not required to use the app and are generally non-refundable except where the law requires a refund. A donation does not buy a subscription or special rights.</p>
        <h3>3. App stores and resellers</h3>
        <p>Download only from the official project page or the download links published there. If a third party charges you for XEN Creator Studio, you did not buy it from us. We do not authorize paid resale of the app.</p>
        <h3>4. Problems</h3>
        <p>If the app does not work, contact us through the Contact page with your version, Windows version and what happened. We try to fix bugs for free.</p>
      </LegalPages>}
      {route === "contact" && <ContactDoc />}
      {route === "about" && <AboutDoc version={version} onEnter={onEnter} onRoute={onRoute} setNotice={setNotice} />}
      {route === "account" && <div className="home-account-page">
        <h2>Your account and data</h2>
        <p>Sign in, create an account, reset your password, sign out, delete your account, or delete local app data. This device build uses a device account stored only on this computer; no email server is needed.</p>
        <AccountSettings />
        <div className="panel shell-info home-data-info">
          <h3>What local data deletion removes</h3>
          <p>Deleting local app data removes settings, download history, media-library index, cached previews and thumbnails, transcription files, project drafts and local account data. It does not delete downloaded video files, exported videos or original media on your disk. Delete those files yourself if you want them gone.</p>
        </div>
      </div>}
    </div>;
  }

  const providers = dash?.providers ?? [];
  const readyNames = providers.filter(item => item.ready).map(item => item.name);
  const missingNames = providers.filter(item => !item.ready).map(item => item.name);
  const requiredKeys = providers.filter(item => item.needsKey && !item.keyOptional);
  const savedKeys = requiredKeys.filter(item => item.keySaved).length;
  const externalCount = dash?.library?.counts?.external ?? 0;
  const tools = dash?.tools ?? null;
  const foundNames = tools ? tools.tools.filter(item => item.found).map(item => item.name) : [];
  const missingTools = tools ? tools.tools.filter(item => !item.found).map(item => item.name) : [];
  const clips = dash?.project?.clips?.length ?? 0;
  const cues = dash?.project?.captions?.count ?? 0;
  const outputs = dash?.project?.outputs?.length ?? 0;
  const findState = providers.length > 0
    ? "7 tabs: YouTube + 6 providers. " + (readyNames.length ? readyNames.join(" and ") + " ready now." : "") + (missingNames.length ? " " + missingNames.join(", ") + " need a key." : "") + (dash?.tubeKey ? " YouTube key saved." : " YouTube needs a key; paste-link works.")
    : "Tube with YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse and Wikimedia Commons.";
  const libraryState = dash?.library
    ? dash.library.total + " assets, " + externalCount + " from outside providers. Top strip: Library + 6 provider tabs."
    : "Bundled assets and outside media. Top strip: Library + 6 provider tabs.";
  const studioState = clips > 0
    ? clips + " clip(s) in " + (dash?.project?.name || "your project") + ". " + cues + " caption cue(s), " + outputs + " output(s)."
    : "Project timeline, trim, clip finder, highlights and export. Open Studio to import a video.";
  const assistantState = tools
    ? "Chat and Job log ready. Local planner needs no AI. Ollama " + (tools.ollamaRunning ? "running with " + (tools.ollamaModel || "a model") : "not running") + "."
    : "Chat, Job log and local planner. No AI model needed for local jobs.";
  const translateState = tools
    ? "Translation: " + (tools.ollamaRunning && tools.ollamaModel ? "Ollama " + tools.ollamaModel : "needs Ollama or an API key") + ". Piper " + (tools.piperReady ? "ready" : "not found") + ". Turn detection from voice change, not diarization."
    : "Speaker turns, translation, voices and translated SRT/VTT. Turn detection from voice change, not diarization.";
  const captionsState = tools
    ? "Styled caption burn-in and SRT/VTT. " + (tools.whisperReady ? "Whisper ready" : "Bundled Whisper tiny.en") + "; FFmpeg " + (tools.ffmpegReady ? "ready" : "not found") + ". " + cues + " cue(s) in current project."
    : "Styled caption burn-in and SRT/VTT from the local transcript. " + cues + " cue(s) in current project.";
  const toolsState = tools
    ? tools.foundCount + " of " + tools.total + " tools detected in " + tools.detectionMs + " ms. Missing: " + (missingTools.length ? missingTools.join(", ") : "none") + ". Found: " + (foundNames.length ? foundNames.join(", ") : "none") + "."
    : "Check Ollama, Piper, FFmpeg, FFprobe, Whisper and yt-dlp on this PC.";
  const settingsState = providers.length > 0
    ? "Outside media keys saved: " + savedKeys + " of " + requiredKeys.length + ". YouTube " + (dash?.tubeKey ? "key saved" : "needs a key") + ". Download folder, cookies, appearance and updates live here."
    : "Outside media keys, YouTube key, download folder, cookies, appearance and updates.";
  const step = clips > 0 ? 4 : externalCount > 0 ? 5 : 1;
  const flowNote = step === 4
    ? "Your project has clips. Keep editing or export the finished file."
    : step === 5
      ? "Your library has media. Add it to Studio or reuse it in a project."
      : "Start in Tube, or paste a link in Download. Then open Studio.";
  const tiles: Array<{ id: string; title: string; state: string; go: string; onClick: () => void }> = [
    { id: "find-media", title: "Find media", state: findState, go: "Open Tube", onClick: () => onEnter("Tube", "tube-heading") },
    { id: "library", title: "My library", state: libraryState, go: "Open Asset Library", onClick: () => onEnter("Asset Library", "asset-source-library") },
    { id: "studio", title: "Studio", state: studioState, go: "Open Studio", onClick: () => onEnter("Studio", "studio-heading") },
    { id: "assistant", title: "Assistant", state: assistantState, go: "Open Assistant", onClick: () => onEnter("Assistant", "assistant-heading") },
    { id: "translate", title: "Translate and dub", state: translateState, go: "Open Translate & dub in Studio", onClick: () => onEnter("Studio", "studio-dub-heading") },
    { id: "captions", title: "Captions and burn-in", state: captionsState, go: "Open Caption styles in Studio", onClick: () => onEnter("Studio", "styled-captions-heading") },
    { id: "tools", title: "Tools detection", state: toolsState, go: "Open Settings > Tools", onClick: () => onEnter("Settings", "settings-tools-heading") },
    { id: "settings", title: "Settings", state: settingsState, go: "Open Settings", onClick: () => onEnter("Settings", "settings-heading") },
  ];
  const steps: Array<{ n: number; title: string; desc: string; onClick: () => void }> = [
    { n: 1, title: "Find media", desc: "Search YouTube or a provider in Tube, or paste a link in Download.", onClick: () => onEnter("Tube", "tube-heading") },
    { n: 2, title: "Studio", desc: "Import or pick the source, then trim.", onClick: () => onEnter("Studio", "studio-source-heading") },
    { n: 3, title: "Captions and audio", desc: "Add text, captions, music, dub and cards.", onClick: () => onEnter("Studio", "studio-captions-audio-heading") },
    { n: 4, title: "Export", desc: "Check the shape and export MP4.", onClick: () => onEnter("Studio", "studio-export-heading") },
    { n: 5, title: "Library", desc: "Find and reuse the finished file in Asset Library.", onClick: () => onEnter("Asset Library", "asset-library-heading") },
  ];

  return <div className="shell-page home-page" ref={rootRef} hidden={!visible}>
    <div className="home-banner" role="note">
      <strong>Free to download</strong> · Version {version} for Windows ARM64 and x64 · No subscription, no paywall · No account needed for local tools
    </div>
    <header className="home-nav">
      <div className="home-brand" aria-hidden="true"><img src="/brand/app-icon.svg" alt="" width="32" height="32" /><span><strong>XEN</strong> Creator Studio</span></div>
      <nav className="home-tabs" aria-label="Home page sections">
        <button type="button" onClick={() => scrollTo("home-features")}>Features</button>
        <button type="button" onClick={() => scrollTo("home-how")}>How it works</button>
        <button type="button" onClick={() => onEnter("Tube")}>Find media</button>
        <button type="button" onClick={() => scrollTo("home-download")}>Download</button>
        <button type="button" onClick={() => scrollTo("home-faq")}>FAQ</button>
        <button type="button" onClick={() => scrollTo("home-footer")}>Legal</button>
      </nav>
      <div className="home-account">
        {signedIn
          ? <><span className="home-signed">Signed in as <strong>{account?.email}</strong></span>
            <button type="button" className="primary" onClick={() => onEnter("Studio")}>Continue to production</button></>
          : <><button type="button" className="secondary" onClick={() => onRoute("account")}>Sign in</button>
            <button type="button" className="primary" onClick={() => onEnter("Download")}>Open the app</button></>}
      </div>
    </header>

    <section className="home-hero" aria-labelledby="home-heading">
      <p className="home-kicker">Free video studio for creators</p>
      <h1 id="home-heading" tabIndex={-1}>Download. Edit. Split long videos into Shorts. Post with confidence.</h1>
      <p className="home-lead">XEN Creator Studio is a free desktop video toolkit. Trim clips, add captions, audio, titles, logos and thumbnails, remove watermarks, check a video against each platform's limits, and turn one long video, movie or series into numbered Shorts and Reels episodes.</p>
      <div className="home-actions">
        <button type="button" className="primary" onClick={() => scrollTo("home-download")}>Download free for Windows</button>
        <button type="button" className="secondary" data-testid="home-find-media" onClick={() => onEnter("Tube")}>Find media</button>
        {signedIn
          ? <button type="button" className="secondary" onClick={() => onEnter("Studio")}>Continue to Studio as {account?.email}</button>
          : <button type="button" className="secondary" onClick={() => onRoute("account")}>Sign in or create an account</button>}
      </div>
      <ul className="home-points">
        <li>100% free to download</li>
        <li>Works on Windows 11 ARM64 and x64</li>
        <li>Your media stays on your computer</li>
        <li>Local account available with no server</li>
      </ul>
    </section>

    <section className="home-dashboard" aria-labelledby="home-dashboard-title">
      <div className="home-start-head">
        <h2 id="home-dashboard-title">Start here</h2>
        <p>Every tool opens from Home. Each card shows what is ready, what needs a key and which tool is missing.</p>
      </div>
      <div className="home-tiles">
        {tiles.map(tile => <button key={tile.id} type="button" className="home-tile" data-testid={"home-tile-" + tile.id} onClick={tile.onClick}>
          <span className="home-tile-kicker">{tile.title}</span>
          <span className="home-tile-state" title={tile.state}>{tile.state}</span>
          <span className="home-tile-go">{tile.go} →</span>
        </button>)}
      </div>
      <div className="home-flow" aria-labelledby="home-flow-title">
        <div className="home-flow-head">
          <h3 id="home-flow-title">Main path: Find media → Studio → Captions and audio → Export → Library</h3>
          <p data-testid="home-flow-current" role="status"><strong>You are here: Step {step} of 5 — {steps[step - 1].title}.</strong> {flowNote}</p>
        </div>
        <ol className="home-flow-steps">
          {steps.map(item => <li key={item.n}>
            <button type="button" data-testid={"home-flow-step-" + item.n} className={"home-flow-step" + (step === item.n ? " current" : "")}
              aria-current={step === item.n ? "step" : undefined} onClick={item.onClick}>
              <span className="home-flow-num" aria-hidden="true">{item.n}</span>
              <span><strong>{item.title}</strong><small>{item.desc}</small></span>
            </button>
          </li>)}
        </ol>
      </div>
    </section>

    <aside className="home-ad" aria-label="Sponsor notice">
      <span className="home-ad-tag">Sponsored</span>
      <p><strong>Your brand here.</strong> Reach creators who edit and post every day. This simple sponsorship slot keeps XEN free to download. Contact the project through the Contact page to ask about placement.</p>
    </aside>

    <section id="home-features" className="home-section" tabIndex={-1} aria-labelledby="home-features-title">
      <h2 id="home-features-title">Everything in one free studio</h2>
      <div className="home-grid">
        <article><h3>Long video to Shorts series</h3><p>Split any long video or full movie into Episode 1, 2, 3 or Part, Reel, Movie, or S01E01 labels. It numbers each part correctly from the video length. You can rename any label before export.</p><button type="button" className="secondary" onClick={() => onEnter("Studio")}>Open the splitter in Studio</button></article>
        <article><h3>Trim and full editing</h3><p>Arrange clips in a sequence, trim and split, add transitions, audio, voice, captions and transcription. Preview before export.</p></article>
        <article><h3>Titles, logo and watermark tools</h3><p>Draw a title on a thumbnail, add your logo or branding watermark, and remove or cover marks on video you own with the cleanup tools.</p></article>
        <article><h3>Platform checks</h3><p>Check shape, length and file size for YouTube, TikTok, Instagram Reels, Facebook, Threads, X, Snapchat and LinkedIn before you export, then check the exported file in Post.</p></article>
        <article><h3>Post drafts and queue</h3><p>Keep one caption and hashtag draft per platform, save pages or channels, queue saved posts with reminders, and copy the post text in one click.</p></article>
        <article><h3>Download and media library</h3><p>Save authorized video or audio, manage a local media library, and send files straight into Studio.</p></article>
        <article><h3>Bundled asset library</h3><p>Search 330 built-in items: backgrounds, textures, overlays, green and blue screens, sound effects, music loops, ambience, transitions and video backgrounds. Preview each item and save a verified copy for your edit.</p><button type="button" className="secondary" onClick={() => onEnter("Asset Library")}>Open the asset library</button></article>
      </div>
    </section>

    <section id="home-how" className="home-section" tabIndex={-1} aria-labelledby="home-how-title">
      <h2 id="home-how-title">How it works</h2>
      <ol className="home-steps">
        <li><strong>Download or import.</strong> Save a video you have rights to use, or import a local file. Your original stays read-only.</li>
        <li><strong>Edit and split.</strong> Trim clips, add captions, titles, audio and branding. Use the series splitter on any long video to make numbered parts.</li>
        <li><strong>Check and export.</strong> Pick your platform to see shape, length and size warnings before export. Export verified MP4 files.</li>
        <li><strong>Post.</strong> Pick the platform and page in Post, copy your caption and hashtags, and open the upload page in your browser. Post saves your drafts and queue on this device.</li>
      </ol>
    </section>

    <section id="home-download" className="home-section home-download" tabIndex={-1} aria-labelledby="home-download-title">
      <h2 id="home-download-title">Download free</h2>
      <p>XEN Creator Studio is free to download. Get the current build from the official project release page. No payment details, no subscription and no trial timer.</p>
      <div className="home-download-grid">
        <article className="home-os home-os-ready">
          <h3>Windows ARM64</h3>
          <p>Setup and MSI installers for Windows 11 on ARM64. Includes FFmpeg, FFprobe, yt-dlp, Deno and the 330-item asset library.</p>
          <p className="home-os-note">Version {version} · MSI or NSIS setup · Free</p>
          <button type="button" className="primary" onClick={() => download(releaseAsset("windows-arm64-setup.exe"))}>Download ARM64 installer (.exe)</button>
          <button type="button" className="secondary" onClick={() => download(releaseAsset("windows-arm64.msi"))}>Download ARM64 MSI</button>
          <button type="button" className="secondary" onClick={() => download(releaseAsset("windows-arm64.zip"))}>Download ARM64 portable ZIP</button>
        </article>
        <article className="home-os home-os-ready">
          <h3>Windows x64</h3>
          <p>Setup and MSI installers for standard 64-bit Windows 10 and Windows 11. Includes FFmpeg, FFprobe, yt-dlp, Deno and the 330-item asset library.</p>
          <p className="home-os-note">Version {version} · MSI or NSIS setup · Free</p>
          <button type="button" className="primary" onClick={() => download(releaseAsset("windows-x64-setup.exe"))}>Download x64 installer (.exe)</button>
          <button type="button" className="secondary" onClick={() => download(releaseAsset("windows-x64.msi"))}>Download x64 MSI</button>
          <button type="button" className="secondary" onClick={() => download(releaseAsset("windows-x64.zip"))}>Download x64 portable ZIP</button>
        </article>
        <article className="home-os">
          <h3>macOS</h3>
          <p>Not available yet. The current code base uses Windows-only features, so a tested macOS build is not published.</p>
          <p className="home-os-note"><strong>macOS build: not available yet.</strong></p>
        </article>
        <article className="home-os">
          <h3>Linux</h3>
          <p>Not available yet. The current code base uses Windows-only features, so a tested Linux build is not published.</p>
          <p className="home-os-note"><strong>Linux build: not available yet.</strong></p>
        </article>
      </div>
      {notice && <p className="message error" role="alert">{notice}</p>}
      <p className="muted">Only download from the official project page. If a third party asks you to pay for XEN Creator Studio, you are not buying it from us. See the Refund and Free Software Policy.</p>
    </section>

    <section id="home-faq" className="home-section" tabIndex={-1} aria-labelledby="home-faq-title">
      <h2 id="home-faq-title">Common questions</h2>
      <div className="home-faq">
        <details open><summary>Is XEN Creator Studio really free?</summary><p>Yes. The app is free to download and use. There is no subscription, no paywall and no in-app purchase for the main tools.</p></details>
        <details><summary>How does the long video to Shorts series work?</summary><p>Open a video in Studio, open Clip finder and find "Long video to Shorts series". Choose a part length in seconds (for example 30 or 60) or a number of parts. Pick a label style such as Episode, Part, Reel, Movie or Season + episode. XEN creates numbered parts across the video. Edit any label and export each part as vertical 9:16, square or wide MP4.</p></details>
        <details><summary>Can I split a video that has several movies or seasons?</summary><p>Yes. Split the video by time or into parts, then choose the Series or movie title and a style such as Movie 1, Movie 2 or S01E01. You can also split a long video in more than one pass for each movie or season, and rename every label to match your real movie names and numbers.</p></details>
        <details><summary>Do I need an account?</summary><p>No account is needed to use the local Download and Studio tools. You can create a free device account on this PC to sign in, reset your password with a recovery code, and delete your account or local data. A hosted account option is available in builds where a XEN identity provider is configured.</p></details>
        <details><summary>Does XEN upload videos to social platforms for me?</summary><p>No. XEN prepares the caption, hashtags, page link and checks, then opens the platform's upload page in your browser. You sign in there and choose the video file.</p></details>
        <details><summary>What happens to my videos and personal data?</summary><p>Your media, projects, drafts and history stay on your computer unless you choose to export or share them. See the Privacy Policy for details, and use Home, Your account and data to delete your account or local app data.</p></details>
        <details><summary>Will macOS and Linux builds be released?</summary><p>The current 0.21.0 build is tested for Windows ARM64 and Windows x64 only. macOS and Linux builds are not yet available because the app still uses Windows-only features. Check the project page for new releases.</p></details>
        <details><summary>Which platforms can I prepare posts for?</summary><p>YouTube / Shorts, TikTok, Instagram Reels, Facebook, Threads, X, Snapchat Spotlight and LinkedIn. Each has its own caption length and video checks.</p></details>
      </div>
    </section>

    <footer id="home-footer" className="home-footer" tabIndex={-1} aria-labelledby="home-footer-title">
      <h2 id="home-footer-title" className="sr-only">Footer</h2>
      <div className="home-footer-grid">
        <div>
          <h3>XEN Creator Studio</h3>
          <p>Free video editing and posting tools that keep your media on your computer.</p>
          <p className="muted">Version {version} · Windows ARM64 and x64</p>
        </div>
        <div>
          <h3>Product</h3>
          <button type="button" onClick={() => onRoute("landing")}>Home</button>
          <button type="button" onClick={() => scrollTo("home-features")}>Features</button>
          <button type="button" onClick={() => scrollTo("home-download")}>Download</button>
          <button type="button" onClick={() => onEnter("Download")}>Download media</button>
          <button type="button" onClick={() => onEnter("Studio")}>Studio</button>
          <button type="button" onClick={() => onEnter("Post")}>Post</button>
          <button type="button" onClick={() => onEnter("Projects")}>Projects</button>
          <button type="button" onClick={() => onEnter("Tube")}>Find media</button>
          <button type="button" onClick={() => onEnter("Asset Library")}>Asset Library</button>
        </div>
        <div>
          <h3>Legal</h3>
          <button type="button" onClick={() => onRoute("privacy")}>Privacy Policy</button>
          <button type="button" onClick={() => onRoute("terms")}>Terms of Service</button>
          <button type="button" onClick={() => onRoute("cookies")}>Cookie Policy</button>
          <button type="button" onClick={() => onRoute("acceptable")}>Acceptable Use Policy</button>
          <button type="button" onClick={() => onRoute("refund")}>Refund Policy</button>
          <button type="button" onClick={() => onRoute("legal")}>Attorney checklist and privacy tracker</button>
        </div>
        <div>
          <h3>Account and support</h3>
          <button type="button" onClick={() => onRoute("account")}>Sign in / Account and data</button>
          <button type="button" onClick={() => onRoute("contact")}>Contact and Support</button>
          <button type="button" onClick={() => onRoute("about")}>About</button>
          <button type="button" onClick={() => scrollTo("home-faq")}>FAQ</button>
        </div>
      </div>
      <p className="home-copyright">© 2027 XEN Creator Studio. Free to download. All third-party tools remain under their own licenses.</p>
    </footer>
  </div>;
}
