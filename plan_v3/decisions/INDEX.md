# Decision index

Decisions #1–#176 remain preserved in [`../DECISIONS.md`](../DECISIONS.md).
New decisions use one immutable ADR per file; corrections are new ADRs that
name what they supersede.

| Decision | Status | Summary |
| --- | --- | --- |
| [#177](ADR-0177-agent-workflow.md) | accepted | Version-controlled executable agent workflow replaces historical-log task selection. |
| [#178](ADR-0178-verified-bytecode-boundary.md) | accepted | Public raw bytecode is structurally verified before a private runtime capability can execute it. |
| [#179](ADR-0179-compiler-nesting-boundary.md) | accepted | One parser-owned budget bounds recursive source syntax before later compiler traversals. |
| [#180](ADR-0180-bounded-io-shutdown.md) | accepted | Owned blocking IO can be safely abandoned while process and socket resources retain stronger cleanup. |
| [#181](ADR-0181-stable-process-identities.md) | accepted | Monotonic thread identities name reusable process slots without stale-id aliasing, and spawn enforces scheduler admission limits. |
| [#182](ADR-0182-managed-resource-accounting.md) | accepted | Managed heap limits use logical live bytes, while scheduler and host resources retain distinct ownership and bounds. |
