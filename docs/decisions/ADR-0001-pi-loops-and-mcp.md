# ADR-0001: Retain the internal scheduler and Pi built-in MCP for V0.1.0

- **Status:** Accepted for V0.1.0
- **Date:** 2026-12-26
- **Requirements:** M07, M08, Q08, Q12

## Context

AARVAK already has a tested Rust worker, durable JSON records and a draft single-dispatcher scheduler. Pi `1.12.0` already provides built-in MCP support. The ecosystem amendment proposes evaluating `@alphacoder-v0/pi-loops` and third-party MCP adapters only where they close demonstrated gaps.

## Decision

1. Complete and retain the internal AARVAK scheduler for V0.1.0.
2. Do not install or run Pi Loops alongside it. This avoids two dispatchers, competing canonical state and an unproven Windows/RPC lifecycle.
3. Treat Pi Loops as a V0.2.0 isolated comparison for richer stateful loops, inbox and verification features.
4. Use Pi `1.12.0` built-in MCP as the only MCP manager.
5. Do not add `pi-mcp-adapter` without a reproducible missing transport, authentication or lifecycle capability.

## Consequences

- V0.1.0 keeps a small dependency closure and preserves existing state.
- Schedule creation, recurrence, deduplication, stale-skip and enable/disable are AARVAK-owned.
- Schedule-to-worker dispatch, occurrence/run linkage and terminal reconciliation are implemented. Remaining scheduler acceptance is controlled fake-Pi dispatch testing, forced-crash boundary recovery, process-aware lock ownership, and packaged Windows/Linux verification.
- Synthetic built-in MCP acceptance evidence must still be completed.
- A future replacement requires exported schedule IDs/history, disabling the old dispatcher first and proving no duplicate occurrence.

## Rollback

The scheduler is isolated to `aarvak-core` contracts, `aarvak-worker::AutomationStore` and the native Automations panel. It can be disabled without changing Pi sessions, provider credentials or repository data. No external package or database migration was introduced.
