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
