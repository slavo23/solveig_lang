# HARDEN-005 — Total runtime resource accounting

## Outcome

Runtime limits describe and enforce meaningful total resource consumption,
including variable-size managed payloads and relevant host-side state.

## Scope

- Inventory managed slots, payloads, strings, bytes, big integers, process
  storage, IO buffers, handles, and host tasks.
- Define a coherent limit vocabulary and ownership model.
- Make allocation failure structured where Rust APIs permit it.
- Preserve bounded/streaming standard-library defaults.

## Acceptance criteria

- [ ] One enormous payload cannot bypass the documented heap/resource budget as
      a single slot.
- [ ] Limits have meaningful units and user-facing names.
- [ ] Accounting does not double-count shared storage.
- [ ] Documentation distinguishes managed heap, process, and host resources.
- [ ] The `vm-runtime` profile passes.
