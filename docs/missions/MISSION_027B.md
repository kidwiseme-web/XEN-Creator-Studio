# XEN CREATOR STUDIO
## MISSION 027B — LIVE AUTHENTICATION, INFRASTRUCTURE QUALIFICATION AND SECURITY CLOSURE

### 1. Mission objective

Complete the outstanding implementation, integration, security and verification requirements of Mission 027.

Transition XEN Creator Studio from a locally tested identity implementation to a genuinely connected, securely authenticated and independently qualified Windows ARM64 development application.

Do not restart Mission 027.

Do not repeat completed infrastructure provisioning.

Do not introduce unnecessary architectural complexity.

Resolve outstanding blockers using evidence, supported tooling and authoritative documentation.

### 2. Absolute project isolation

The only authorized external project resources are:

**GitHub repository:**
`https://github.com/quickcastitapp/xen-creator-studio`

**GitHub repository ID:**
`1474677818`

**Supabase development project:**
`thznjrnswcenmrynpdzp`

**Supabase dashboard:**
`https://supabase.com/dashboard/project/thznjrnswcenmrynpdzp`

**Supabase organization:**
The dedicated XEN Creator Studio organization established during Mission 027.

Verify its recorded organization identifier before performing organization-dependent operations.

No other repository, database, organization, application or external project is authorized.

Do not inspect, modify, reuse, clone, migrate, rename, delete or otherwise interact with unrelated resources.

Do not assume project relationships.

Do not perform broad account-wide discovery when the exact authorized resource is already known.

Technical access is not authorization.

If a resource identity cannot be verified, stop the affected operation and request clarification.

Enforce this permanently through the infrastructure registry, Guardian, watchdogs and engineering procedures.

### 3. Current verified baseline

Reconcile the following reported evidence against the existing engineering records:

- Dedicated private GitHub repository established.
- Audited 96-file source snapshot uploaded.
- Baseline commit verified on `main`.
- Draft PR #1 contains identity and migration corrections.
- Dedicated Supabase development project provisioned on the Free plan.
- Live read-only database query succeeded.
- Codex database connector encountered OAuth callback validation failure.
- Hosted database migration remains pending.
- All 56 runnable Windows ARM64 tests passed.
- 49 fixture-dependent tests were reported as ignored.
- Disposable PostgreSQL tests passed for account isolation, MFA enforcement and session revocation.
- Live desktop authentication remains unqualified.
- Installed 0.1.19 remains preserved.
- Qualified portable 0.1.33 remains preserved.

Do not classify ignored tests as passed.

Do not classify local PostgreSQL verification as hosted Supabase verification.

Do not classify read-only connectivity as successful authentication.

### 4. Mandatory continuity

Read and reconcile the existing:

- AGENTS.md
- PROJECT_STATE.md
- DECISIONS.md
- INFRASTRUCTURE_REGISTRY.md
- XEN_MISSION_027_CHECKPOINT.md
- XEN_MISSION_027_REPORT.md
- Security register.
- Verification matrix.
- Requirements traceability.
- Release blockers.
- Architecture decisions.
- Original Mission 027 directive.
- Consolidated infrastructure authorization.

Preserve completed work.

Record the current branch, commit, working-tree status and pending operations.

Preserve all existing recovery artifacts.

### 5. GitHub baseline verification

Verify the exact authorized private repository.

Confirm:

- Repository identity.
- Private visibility.
- Baseline commit.
- Expected source snapshot.
- Draft PR #1.
- Development branch.
- Current working-tree relationship.
- Source-transfer exclusions.
- Remote recovery procedure.

Previously reported references:

Baseline commit:
`e12ac18fe88b7ba89f1ef5c27bad15c2cabe6a1a`

Draft PR:
`https://github.com/quickcastitapp/xen-creator-studio/pull/1`

Previously reported PR head:
`ea320f9fbff543fb78473eef1efea1c3cf692f4c`

Development branch:
`codex/mission-027-identity-validation`

Reconcile any subsequent legitimate changes.

Do not force-push.

Do not merge the draft PR prematurely.

### 6. Supabase OAuth callback investigation

Investigate the exact Codex database connector OAuth callback validation failure.

Determine whether the failure originates from:

- Connector configuration.
- OAuth redirect registration.
- Callback URL validation.
- OAuth state validation.
- PKCE handling.
- Expired authentication state.
- Browser authentication context.
- Local callback handling.
- Codex version compatibility.
- MCP server compatibility.
- Project-scoped permissions.
- Provider-side authorization.

Use current official documentation and supported diagnostics.

Do not invent the root cause.

Do not disable callback validation.

Do not disable PKCE, state validation, TLS verification or other security protections.

Do not expose OAuth credentials in logs or reports.

Do not weaken Windows security or AppContainer isolation.

### 7. Supported connection recovery

Attempt bounded, supported recovery of the project-scoped Supabase connector.

If owner authentication is necessary, provide the exact required action.

If the connector cannot be qualified, evaluate an authorized supported alternative:

- Native Supabase CLI.
- Supabase Management API.
- Supported database migration tooling.
- Official SDKs.
- Secure project-scoped database connectivity.

A working supported alternative is acceptable when properly verified and documented.

MCP connectivity is useful but must not become an artificial blocker when a secure supported alternative exists.

Never bypass provider authentication.

Never use unrelated project credentials.

Never expose privileged database credentials to the desktop application.

### 8. Connection boundary qualification

Independently verify:

A. Codex to GitHub.

B. Git transport to the dedicated repository.

C. Codex to Supabase management interface.

D. Authorized migration tooling to the dedicated development database.

E. XEN Creator Studio to Supabase Auth.

F. XEN Creator Studio to authorized database operations.

G. Guardian to appropriate connection-health evidence.

H. Watchdogs to bounded failure detection and recovery.

For each boundary record the exact target, authentication method, permission scope, verification operation and outcome.

### 9. Zero-cost enforcement

Reconfirm the dedicated development project remains within authorized Free-plan limits.

Do not enable paid features.

Do not add payment methods.

Do not provision additional projects.

Do not enable paid compute, storage, email services or monitoring.

Do not enable unapproved usage-based billing.

Do not evade provider limits.

If a necessary operation introduces financial exposure, stop that operation and report the blocker.

Continue independent authorized work.

### 10. Hosted migration preflight

Before applying any migration:

- Verify project ID `thznjrnswcenmrynpdzp`.
- Verify the dedicated development environment.
- Verify the organization relationship.
- Inspect the current schema of this project only.
- Verify migration history.
- Detect unexpected schema drift.
- Review all pending SQL.
- Review grants and permissions.
- Review RLS policies.
- Review database functions.
- Review security-definer functions.
- Review function search paths.
- Review dependencies and constraints.
- Establish a safe recovery procedure.

Use the minimum required schema inspection.

Do not export private data unnecessarily.

Do not reset or drop the hosted database.

### 11. Migration security review

Review the existing migration:

`supabase/migrations/20261127152923_xen_identity_profiles.sql`

Review the associated policy tests:

`supabase/tests/identity_policies.sql`

Review native identity implementation:

`src-tauri/src/identity.rs`

Verify the correctness of:

- Account ownership.
- Profile creation.
- Role assignment.
- Database grants.
- Default-deny authorization.
- Cross-account isolation.
- MFA assurance enforcement.
- Session revocation.
- Audit-event privacy.
- Function privileges.
- Direct API access.
- Privilege escalation prevention.

Pay particular attention to differences between the disposable PostgreSQL harness and actual Supabase Auth and PostgREST behavior.

Do not assume local test equivalence.

### 12. Hosted migration execution

The owner authorizes applying the reviewed Mission 027 identity migrations to the exact dedicated XEN development project.

Proceed only after the preflight and security review pass.

Use supported migration tooling.

Prefer transactional execution where supported.

Verify migration completion independently.

Verify resulting schema, grants, functions and policies.

Verify migration history.

Verify that a repeated migration command does not create unintended changes.

Do not perform destructive resets.

Do not modify unrelated resources.

If migration fails, preserve evidence, determine the failure boundary and execute only the qualified recovery procedure.

### 13. Hosted database authorization tests

Use disposable development identities and synthetic records.

Verify against the actual hosted database:

- Anonymous access restrictions.
- Authenticated access restrictions.
- Account A access to its own authorized data.
- Account B access to its own authorized data.
- Account A denial when accessing Account B data.
- Account B denial when accessing Account A data.
- Unauthorized insert rejection.
- Unauthorized update rejection.
- Unauthorized deletion rejection.
- Role escalation rejection.
- Editable metadata escalation rejection.
- Direct API enforcement.
- Restricted account behavior.
- Private audit-event enforcement.

Test both allowed and denied operations.

Do not rely exclusively on frontend controls.

### 14. Live registration

Qualify actual development registration through supported Supabase Auth functionality.

Verify:

- Valid registration.
- Invalid registration.
- Duplicate registration handling.
- Password requirements.
- Enumeration-resistant responses.
- Verification requirements.
- Rate-limit behavior.
- Appropriate error handling.

Use controlled disposable identities.

Do not use unrelated personal accounts.

Do not create large numbers of test users.

### 15. Email verification

Verify the actual email-verification flow.

Evaluate current Free-plan email restrictions and supported test arrangements.

Verify where supported:

- Verification email generation.
- Correct redirect behavior.
- Valid verification.
- Expired verification rejection.
- Reused token rejection.
- Resend behavior.
- Unverified account restrictions.

Distinguish genuine mailbox delivery from simulated or administrative confirmation.

Do not classify administrative email confirmation as end-to-end email delivery verification.

If owner-controlled mailbox access is necessary, request the exact limited action.

Do not configure paid SMTP infrastructure.

### 16. Live sign-in and sign-out

Verify actual hosted authentication:

- Valid credentials.
- Invalid credentials.
- Unverified account handling.
- Restricted account handling.
- Session establishment.
- Session persistence.
- Current-session sign-out.
- Supported broader session revocation.
- Appropriate error responses.
- Offline sign-out semantics.

Never log passwords or raw tokens.

### 17. Native identity validation

Verify the existing native session validation corrections.

Validate appropriate:

- Token issuer.
- Token audience.
- Subject.
- Session identifier.
- Expiration.
- Provider verification.
- Clock-skew handling.
- Session consistency.

Reject malformed, expired, incorrectly scoped and untrusted authentication responses.

Do not rely on merely decoding a token.

Establish cryptographic or provider-backed verification appropriate to the supported architecture.

### 18. Windows credential security

Verify actual native credential behavior on Windows ARM64.

Test:

- Secure session storage.
- Application restart.
- Session retrieval.
- Session refresh.
- Sign-out cleanup.
- Profile isolation.
- Invalid credential handling.
- Revoked credential handling.
- Interrupted operations.

Verify that credentials do not appear in:

- WebView local storage.
- Ordinary application settings.
- Project files.
- Logs.
- Crash reports.
- Git.
- Exported packages.
- Templates.
- Artifacts.

Preserve existing native security boundaries.

### 19. Session lifecycle

Verify actual provider session behavior.

Include:

- Access-token expiration.
- Refresh-token rotation.
- Concurrent refresh handling.
- Refresh failure.
- Revoked refresh credentials.
- Session persistence.
- Application restart.
- Network interruption.
- Bounded retries.
- Offline behavior.
- Reauthentication requirements.

Distinguish refresh-token revocation from the remaining validity of previously issued access tokens.

Do not claim immediate universal revocation unless the actual provider and application enforcement demonstrate it.

### 20. Password reset and recovery

Qualify supported password recovery flows.

Verify:

- Reset request.
- Appropriate enumeration resistance.
- Recovery-link handling.
- Token expiration.
- Single-use behavior where supported.
- Password update.
- Session implications.
- Recovery failure.
- Cancellation.

Do not implement insecure recovery shortcuts.

Do not introduce security questions.

Do not bypass MFA.

### 21. MFA qualification

Verify actual supported MFA functionality.

Use disposable development accounts.

Test:

- Enrollment.
- Challenge.
- Verification.
- Invalid challenge rejection.
- Assurance-level enforcement.
- Protected operation denial without required assurance.
- Protected operation success with required assurance.
- Factor removal and recovery boundaries where supported.

Protect enrollment secrets and recovery material.

Do not record QR codes, TOTP secrets or authentication codes in engineering reports.

### 22. Account and profile management

Verify the actual desktop account experience.

Include:

- Profile display.
- Authorized profile editing.
- Account status.
- Account preferences.
- Security controls.
- Session information where supported.
- Appropriate privacy information.
- Sign-out.
- Offline behavior.
- Error recovery.

Do not present unavailable provider capabilities as functioning controls.

Do not add unnecessary personal-data collection.

### 23. Super Admin preparation

Preserve the previously designated future administrator identity:

`maksimumgreenelectronics@gmail.com`

Do not grant administrative privileges based solely on this email address.

Do not provision the owner's real privileged account during routine development testing.

Verify the server-side administrative provisioning architecture using disposable identities.

Require:

- Verified ownership.
- Immutable account identity.
- Explicit trusted provisioning.
- Strong MFA.
- Server-controlled authorization.
- Replay prevention.
- Audit evidence.
- Revocation.
- Secure recovery.

Preserve the real administrator activation gate for separate owner authorization.

Do not begin Mission 028 administration dashboard implementation.

### 24. Exact desktop authentication verification

Test the actual Windows ARM64 XEN Creator Studio application using an isolated development profile.

Verify real hosted connectivity through the application.

Do not substitute a browser-only test, API script or mocked provider for desktop qualification.

Test:

- Registration.
- Verification handling.
- Sign-in.
- Profile loading.
- Profile editing.
- Session persistence.
- Application restart.
- MFA where supported.
- Sign-out.
- Session revocation.
- Provider failure.
- Network interruption.
- Return to local mode.

Record the exact executable and configuration used.

Do not expose private credentials in screenshots.

### 25. Local-first regression

Authentication must remain optional for local functionality.

Verify representative existing workflows:

- Application startup without an account.
- Download workspace.
- Library.
- Studio.
- Voice.
- Local transcription.
- Projects.
- Production templates.
- Artifacts.
- Local export.
- Project save and reopen.
- Guardian reporting.

Test signed-out and provider-unavailable conditions.

No automatic private media uploads.

No automatic project association or synchronization.

No mandatory authentication modal preventing local use.

### 26. Accessibility and account experience

Verify account controls using the established accessibility requirements.

Include:

- Keyboard navigation.
- Logical focus order.
- Accessible labels.
- Visible focus.
- Error announcements.
- Password-manager compatibility.
- Paste support.
- Accessible dialogs.
- Light, Dark and Auto appearance.
- Reduced motion.
- Appropriate contrast.
- Recovery from authentication errors.

Preserve existing human-verification limitations.

Do not claim specific audible Narrator verification without supporting evidence.

### 27. Global Guardian integration

Extend the existing shared Guardian architecture to cover actual identity and infrastructure behavior.

Include:

- Project Identity Guardian.
- Infrastructure Authorization Guardian.
- Authentication Guardian.
- Session Guardian.
- Credential Guardian.
- Permission Guardian.
- Database Security Guardian.
- Privacy Guardian.
- Migration Guardian.
- Recovery Guardian.
- Network Guardian.
- Cost Guardian.
- Audit Guardian.

These are logical responsibilities within the established architecture.

Do not create redundant heavyweight processes.

Guardian must prevent or report incorrect project targeting before external writes.

Guardian must not require privileged infrastructure credentials inside the ordinary desktop application.

### 28. Global watchdogs

Verify operational watchdog protections for:

- Incorrect repository identity.
- Incorrect database project identity.
- Unauthorized environment selection.
- Authentication timeout.
- OAuth callback timeout.
- Session refresh timeout.
- Concurrent refresh contention.
- Migration interruption.
- Network failure.
- Provider unavailability.
- Rate limiting.
- Credential expiration.
- Session revocation.
- Application shutdown.
- Recovery.
- Secret leakage prevention.
- Resource consumption.

Use bounded retries and deadlines.

Avoid indefinite polling.

Avoid unnecessary background services.

Do not terminate unrelated processes.

Do not bypass security review.

### 29. Security threat-model update

Update the identity and infrastructure threat model using actual implementation evidence.

Cover:

- Credential theft.
- Token replay.
- Session fixation.
- Account enumeration.
- Credential stuffing.
- OAuth callback manipulation.
- Token substitution.
- Cross-account access.
- Privilege escalation.
- Insecure direct object references.
- RLS misconfiguration.
- Security-definer abuse.
- Service-role exposure.
- WebView compromise.
- Connector compromise.
- Incorrect project targeting.
- Secret leakage.
- Provider outage.
- Unauthorized spending.

Record mitigations, test evidence and remaining risks.

Do not claim comprehensive security merely because automated tests pass.

### 30. Ignored test reconciliation

Investigate the 49 previously reported fixture-dependent ignored tests.

Classify each test or related test group.

Determine:

- Why it was ignored.
- Which fixtures are required.
- Whether it is relevant to Mission 027.
- Whether it covers a security-critical boundary.
- Whether it can be executed safely.
- Whether existing evidence satisfies its intended requirement.

Execute relevant security-critical tests where fixtures can be obtained safely and within authorized resource limits.

Do not change tests merely to obtain a passing count.

Do not silently remove ignored tests.

Record remaining limitations with stable identifiers.

### 31. Performance and resource qualification

Measure the effect of identity integration on the Surface Pro X.

Evaluate:

- Startup responsiveness.
- Local workspace readiness.
- Memory consumption.
- Authentication latency.
- Session refresh overhead.
- Network request frequency.
- Background activity.
- Shutdown behavior.
- Offline responsiveness.

Compare against relevant existing evidence.

Do not allow remote provider availability to block local application readiness.

Avoid unnecessary background infrastructure.

### 32. Draft PR review

Review draft PR #1 after live qualification.

Inspect the complete proposed change set.

Verify:

- Correct native identity validation.
- Correct migration implementation.
- Correct security policies.
- Relevant test coverage.
- No credential exposure.
- No private data exposure.
- No unrelated changes.
- Updated engineering documentation.
- Appropriate regression results.

Add necessary corrections to the existing authorized development branch.

Do not create redundant pull requests unnecessarily.

Do not merge until all applicable security-critical acceptance requirements are satisfied.

If qualified, prepare the PR for final review and report its merge readiness.

Preserve the draft or blocked status if significant requirements remain outstanding.

### 33. Candidate release qualification

If the remaining Mission 027 implementation is sufficiently qualified, prepare the next appropriate Windows ARM64 development candidate.

Expected version:

`0.1.34`

Use the established release process.

Include:

- Exact executable identity.
- ARM64 architecture verification.
- Integrity manifest.
- Configuration classification.
- Dependency documentation.
- Security verification.
- Regression evidence.
- Known limitations.
- Recovery instructions.

Do not package credentials.

Do not package privileged development infrastructure keys.

Do not present an unsigned development candidate as a commercially qualified release.

Do not create a new version merely to record infrastructure configuration.

### 34. Existing release preservation

Preserve:

- Installed XEN Creator Studio 0.1.19.
- Qualified portable XEN Creator Studio 0.1.33.
- Existing owner settings.
- Existing download history.
- Existing projects.
- Existing Library data.
- Existing templates.
- Existing artifacts.
- Existing model packs.
- Existing recovery points.
- Existing installation identity.
- Existing Desktop shortcut.

Verify applicable integrity evidence.

Do not replace the installed application.

Do not bypass independent Windows ARM64 installer qualification.

Do not weaken signing, rollback or commercial release requirements.

### 35. Infrastructure registry

Update the permanent infrastructure registry with:

- Exact authorized GitHub repository.
- Repository identifier.
- Baseline and development commits.
- Pull request status.
- Exact authorized Supabase project.
- Verified organization identifier.
- Environment.
- Authentication methods.
- Permission boundaries.
- Connector status.
- CLI status.
- Migration status.
- Cost classification.
- Application connectivity.
- Guardian responsibilities.
- Watchdog responsibilities.
- Recovery procedures.
- Remaining blockers.

Never record raw credentials.

Record the permanent project-isolation rule.

### 36. Durable engineering documentation

Update all relevant existing engineering records.

Preserve:

- Project state.
- Decision history.
- Requirements traceability.
- Research evidence.
- Security findings.
- Verification matrix.
- Release blockers.
- Infrastructure registry.
- Guardian architecture.
- Watchdog architecture.
- Mission 027 implementation report.
- Mission 028 handoff requirements.

Preserve the owner's established engineering principles.

Do not invent missing definitions of the owner's 4+15 principles.

Every unresolved requirement must have a stable identifier, evidence, status and next action.

### 37. Owner interaction protocol

Complete all independent authorized work before requesting assistance.

Where owner involvement is genuinely required, provide:

- Exact action.
- Exact provider.
- Exact authorized project.
- Reason.
- Requested permission.
- Security implications.
- Financial implications.
- Expected result.

Do not request passwords, raw tokens, MFA codes or recovery secrets through ordinary conversation.

Do not repeatedly request permissions already granted.

Do not make unrelated account changes.

### 38. Mission acceptance gate

Mission 027 may be considered fully qualified only when the applicable requirements have supporting evidence for:

- Dedicated GitHub repository.
- Safe remote source preservation.
- Dedicated Supabase development project.
- Verified zero-cost eligibility.
- Secure migration connectivity.
- Hosted identity migration.
- Hosted RLS enforcement.
- Live registration.
- Email verification.
- Live sign-in.
- Secure native credential storage.
- Session lifecycle.
- Password recovery.
- MFA.
- Two-account isolation.
- Privilege escalation prevention.
- Exact desktop authentication.
- Local-first regression.
- Guardian enforcement.
- Watchdog enforcement.
- Recovery procedures.
- Documentation.
- Existing release preservation.

Where an external limitation prevents verification, record the exact blocker.

Do not downgrade a mandatory security requirement merely to close the mission.

### 39. Final A–Z report

Provide:

A. Executive summary.

B. Project authorization compliance.

C. GitHub verification.

D. Supabase project verification.

E. OAuth failure investigation.

F. Supported connection recovery.

G. Hosted migration preflight.

H. Hosted migration execution.

I. Database authorization.

J. Registration.

K. Email verification.

L. Live sign-in and sign-out.

M. Native credential security.

N. Session lifecycle.

O. Password recovery.

P. MFA.

Q. Account isolation and privilege protection.

R. Exact desktop verification.

S. Local-first and accessibility regressions.

T. Guardian implementation and evidence.

U. Global watchdog implementation and evidence.

V. Ignored test reconciliation.

W. Performance and resource measurements.

X. Draft PR and candidate release status.

Y. Remaining blockers and owner actions.

Z. Mission 028 readiness and handoff.

Use accurate classifications:

VERIFIED

PARTIALLY VERIFIED

BLOCKED

AWAITING OWNER ACTION

NOT APPLICABLE

Distinguish implementation, unit tests, local database tests, hosted provider tests, exact desktop tests and human verification.

### 40. Final directive

Finish Mission 027.

Resolve the connection blocker without weakening security.

Apply the qualified hosted migration.

Prove actual authentication.

Prove actual authorization.

Prove account isolation.

Prove secure session handling.

Prove MFA enforcement.

Prove local-first continuity.

Protect every unrelated project.

Enforce explicit authorization.

Enforce zero-cost policy.

Enforce Guardian.

Enforce global watchdogs.

Preserve engineering continuity.

Preserve existing releases.

Do not fabricate verification.

Do not begin Mission 028.

Complete all authorized work that can be completed safely.

BEGIN IMMEDIATELY.