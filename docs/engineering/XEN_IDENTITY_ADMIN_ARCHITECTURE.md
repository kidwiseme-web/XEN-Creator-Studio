# XEN identity and administration architecture

Status: design only. XEN Creator Studio's local Download and Studio remain usable without an account. Connected services will require explicit opt-in and an internet connection.

## Architecture and providers

Use an identity provider for authentication and a separate XEN service for authorization and business operations. The desktop is a public client. Open the system browser for authorization code with PKCE, bind the callback to the request with state and nonce, and validate issuer, audience, signature and expiry. Prefer an OS-protected refresh credential store. Keep access tokens short-lived and process-local. Avoid desktop client secrets. An approved loopback callback must bind expressly to loopback and close after one verified exchange. [OAuth for native apps](https://www.rfc-editor.org/rfc/rfc8252)

Supabase Auth and PostgreSQL are candidates for a small team because they provide account flows, session APIs, MFA and row-level controls. XEN must still enforce role and resource ownership on its privileged server. An OIDC provider such as Auth0 is an alternative if its account recovery, phishing-resistant factor support and enterprise federation fit better. Consider a separate workforce identity provider for the administration console. Require a disposable pilot to verify native desktop callback, session and revocation behavior, passkeys or security keys, recovery, MFA freshness, service costs, privacy terms, and provider portability before selection. [Supabase sessions](https://supabase.com/docs/guides/auth/sessions) · [Supabase MFA](https://supabase.com/docs/guides/auth/auth-mfa) · [Auth0 PKCE](https://auth0.com/docs/get-started/authentication-and-authorization-flow/authorization-code-flow-with-pkce)

## Threat model and data boundaries

| Risk | Control |
| --- | --- |
| Account takeover, enumeration and abusive recovery | Generic responses, rate limits, single-use links with short expiry, phishing-resistant MFA for operators, notification and revocation after recovery. |
| Client forges identity, role, scope or tenant | Validate tokens on the service, use immutable subject IDs and current server-side role assignments, authorize every action and object, separate administrative audience and session. |
| Stolen session or operator credential | Short token lifetime, device list and targeted revocation, refresh rotation, step-up MFA for sensitive changes, limited service identities, secret rotation. |
| Delegated role grants or support access expose another user's data | Narrow roles, case-linked access, dual control for critical grants, tenant checks, minimum fields and access auditing. |
| Insider suppresses audit logs or exports sensitive data | Separate append-only audit sink and access roles, tamper alerts, export restrictions and retention policy. |
| Systems accidentally receive a project or raw media | Desktop paths, clips, projects, histories and voice references remain local. User-approved upload names the specific asset and recipient. Roles cannot command a desktop to access or upload its files. |
| Webhook or billing replay | Validate provider signature and timestamp, deduplicate event IDs and verify account association before changing entitlements. |

Keep private role assignments, billing references and audit records outside any public Data API namespace. Apply database ownership and tenant checks in addition to service authorization if PostgreSQL is selected. Store payments with a qualified processor. Store only required account and opt-in service records after documenting retention, backups, and deletion.

## Roles and permissions

| Capability | Member | Support | Release | Security | Billing | Super Admin |
| --- | --- | --- | --- | --- | --- | --- |
| Profile, device sessions, export/deletion request | Own | Account status and linked case | — | Investigative minimum | — | Delegated review |
| User lookup and suspension | — | Status review and suspension request | — | Suspend or restore with reason | — | Approve escalations |
| Roles and scopes | — | — | — | Audit and request | — | Approve with fresh MFA and second reviewer |
| Releases, rollout, flags and notices | — | Read public state | Stage and operate channels | Security hold | — | Approve critical change with independent reviewer |
| Audit and incident management | Own security notices | Case history | Release audit | Restricted security audit and revocation | Billing audit | Audit access review |
| Services, jobs, templates and connectors | Own authorized data | Case-limited | Platform assets | Operational scopes and restrictions | — | Delegate scoped operations |
| Plans, refunds, licensing, quotas | Own | Case-limited read | — | Fraud hold | Scoped changes and approval limits | Approve exceptional terms |
| Feedback and tickets | Own | Work assigned cases | Assigned product issues | Assigned incidents | Assigned billing cases | Escalations only |
| Content moderation | Own reports | Assigned reviews of shared content | Platform-owned content | Escalated incidents | — | Policy and appeal oversight |

Separate routine roles from elevated roles. Expire grants for temporary duties and use approval for high-impact changes. Membership in one role grants no access to unrelated tenants, billing, signing keys, or local media. Keep installer signing in a separate release service with auditable access.

## Initial Super Admin and recovery

The owner-designated candidate is `maksimumgreenelectronics@gmail.com`. Begin from a private deployment ceremony. Two authorized operators confirm the owner through a separate channel and confirm email verification in the chosen identity provider. Enroll and verify a phishing-resistant factor, with separately stored backup factors. Bind the initial assignment to the immutable provider issuer and subject through a server-only, expiring, single-use provisioning transaction. Record approving identities, expiry and request ID. Consume the transaction, revoke provisioning credentials, and alert independent contacts. Public signup always creates a standard member. The email string is never an authorization predicate and never appears in the production client.

For admin recovery, require independent approvers, out-of-band identity proof, fresh factor enrollment and revocation of all old sessions. Keep emergency access identities under separate custody with hardware-backed authenticators. Alert on any use and test the recovery procedure periodically. Never recover an elevated role through an email link alone. [Emergency access principles](https://learn.microsoft.com/en-us/entra/identity/role-based-access-control/security-emergency-access)

## Account and operator workflows

- Sign-up and verification establish a member account. Sign-in and MFA issue a scoped session. Sign-out revokes the refresh session. The device page shows last access and supports revocation. Password resets are short-lived, generic to observers, and notify the account holder. Reauthenticate before changing email, enrolling factors, linking providers, or changing recovery methods.
- Scope connector authorization to the selected provider and action. Surface authorization, expiration, revocation, and rotation in settings. Keep connector tokens in the service secret store if a user approves its server-side use. Otherwise keep them in the OS credential store.
- Profile preferences are separate from local project and Download preferences. Export account data after reauthentication. Deletion cancels account sessions, initiates documented deletion and retention, and leaves local source media and projects with the owner.
- Administration requires recent MFA, reason and ticket for sensitive changes. Write target ID, actor subject and role, time, request ID, outcome, reason, and approved before/after metadata to a restricted audit sink. Avoid secrets, tokens, raw payloads, and unnecessary personal data. Alert on role grants, factor recovery, unusual mass access, and release-channel changes.
- Support and moderation access only the categories of service data needed for the assigned case. Ops may retry an idempotent job or quarantine a resource with a recorded reason. Financial refunds and promotions require independent approval above configured limits. Suspensions, alert triage, release rollback and credential rotation each have separately audited workflows.

## Delivery phases

1. Local account-free operation and disposable provider evaluation.
2. Optional member account and consent, session revocation, privacy review, and a minimal service authorization test suite.
3. Separate operator console with scoped role tests, approval, audit retention and recovery exercises. Bootstrap the intended initial administrator only after deployment review and secure provisioning.
4. Add connectors, shared assets and billing with separate privacy, entitlement, abuse and operational gates. Verify authorization with tests for wrong tenant, revoked session, stale grant, lost factor, replayed action and cross-role requests.
