# Architecture decisions

The [project decision log](../../DECISIONS.md) remains authoritative for historical decisions.

## Studio worker lifecycle

Start with a debug-only broker to exercise the full native media path. Copying user-authorized sources under a read-only handle avoids granting the container access to the original tree and makes grant revocation a deletion of owned resources. It increases copy and disk I/O per subprocess. Original-file ACL edits would avoid copying, but require reliably restoring security descriptors after crashes and coordinating with other owners. A restricted token alone does not provide the same selective file and network model. Keep the production launch behind a separate future promotion decision.

The worker journal records ownership and stage transfer. The existing Studio export ledger records full verification and final publication. A cleanup failure retains diagnostics and the journal for retry. A developer who opts in receives an explicit failure if isolation cannot run.

## Background jobs

| Option | Behavior and trade-off |
| --- | --- |
| In-process queue | Simple Studio cancellation, shared resource limits, visible progress and low privileges. App exit ends work, so keep durable receipts for recoverable boundaries. Suitable today. |
| Persistent local queue | Captures approved identity and state across restart, supports idempotency and retry. Requires schema, ownership, retention and privacy controls. Current Download models paused recovery. Use for approved indexing or explicit deferred conversions when needed. |
| App-managed scheduling | Can respect current app visibility, user intent, power and shared CPU/I/O constraints. Works while app runs. Avoid periodic polling and automatic start of sensitive work. |
| Windows Task Scheduler | Useful for approved launch-on-event or maintenance with the app closed. Adds permissions, login conditions, battery behavior, cleanup on uninstall, and an unattended activity surface. Require explicit consent and a bounded workload. |
| External scheduler | Adds deployment and privacy cost. Consider only for a deliberate remote workflow. |

Retain current Studio serial work plus durable receipts. Reuse the Download queue approach for future user-visible local work, with logged state transitions, explicit retry/cancel, cooperative yielding, battery controls, and per-workload limits. Scope logs to IDs and errors. Scheduling infrastructure remains deferred under XEN-JOBS-001.

## Mission 013 broker ownership

Validate selected paths through Win32 file handles and commit the directory identity before granting worker rights. Preserve pending recovery if identity fails. Keep the worker's only writable surface in operation-owned scratch and leave verified publication with the host. Keep the development feature and launch opt-in, and continue profiling the cost of applying grants and staging tools. [Security evidence](../SECURITY_AUDIT.md)

## Mission 014 ACL grant choice

The measured baseline repeatedly launched an ACL utility for staging grants. A checked-handle DACL merge retains the same operation-owned rights and keeps existing ACEs. Inputs and scratch keep their required inheritance. The scratch integrity change still uses the existing utility. Persistent shared caches have more complex lifecycle and cross-job permission risks, so tool snapshots remain per job. [Security audit](../SECURITY_AUDIT.md) · [Performance evidence](../QA_REPORT.md)

## Mission 022C processing separation and database compatibility

Use FFprobe header reads and one-frame FFmpeg thumbnails independently of the owned preview proxy. Keep the existing Studio frame-level path. Store multiple collection memberships and fingerprinted digests in schema 1; preserve older records and reject writes from older catalog clients. [Detailed rationale, threat model, and recovery procedure](XEN_MISSION_022C_ARCHITECTURE.md)

## Mission 026B project identity and recovery

Keep the composition in the existing Studio project file and application recency in a bounded, local catalog. Version 7 adds validated template information. Restore named checkpoints into new files. A video package may contain only authorized and verified local video bytes with indexed manifest entries. Existing native worker and source grants remain authoritative. [Architecture](XEN_MISSION_026B_ARCHITECTURE.md)

## Mission 027 separate provider boundaries

Keep Git hosting and Supabase engineering permissions outside the XEN desktop. The browser or official tooling mediates owner sign-in. A dedicated Free organization and project isolate synthetic accounts. The native client pins the project origin and accepts only a publishable key. Scope read-only MCP to the exact project. Preserve the application identifier. [Provider decision](XEN_MISSION_027_PROVIDER_DECISION.md)

Mission 027B pins native identity to the dedicated development origin. The existing identity migration relies on Supabase's runner transaction to commit the schema and ledger together. The guarded development-only CLI route uses the exact verified pooler and its trusted CA. [027B checkpoint](XEN_MISSION_027B_CHECKPOINT.md)
