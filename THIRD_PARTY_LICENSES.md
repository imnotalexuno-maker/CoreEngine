# Third-Party Components and Licenses

This inventory is tied to the Phase 3 source audit in `docs/phase3-integration-audit.md`.

## Included

| Component | Pinned source | License | Use |
|---|---|---|---|
| Rook `rook-dom`, `rook-types` | `AsyncFinn/rook@81690e1c417c5c73b09e9330461990cf2bfc1985` | Apache-2.0 | Roblox-like Instance/Workspace tree and Roblox datatypes |
| Rook notice | Same revision | Notice preserved in root `NOTICE` | Attribution and project independence statement |

Rook's own direct dependency declarations include `glam`, `rbx_types`, `rbx_reflection`, `slotmap`, `rustc-hash`, and `thiserror` through the selected crates. The exact resolved transitive set must be checked from the generated `native/Cargo.lock` and an SPDX/license report before distribution. No claim of a completed full transitive-license scan is made here.

## Audited, not included

| Component | Revision | License | Decision |
|---|---|---|---|
| rbx-native | `chteau/rbx-native@1862406a8de08cbe0b3bd73124f1fb2ee0bc80bc` | MIT at repository root; vendored/embedded components have separate notices | No crate included: DOM, formats, simulation, Luau, mesh, and renderer overlap with or depend on a competing custom runtime. See the audit document. |

Do not treat a repository root license as the license for every vendored, embedded, or transitive dependency. Preserve upstream license texts and notices for any later addition.
