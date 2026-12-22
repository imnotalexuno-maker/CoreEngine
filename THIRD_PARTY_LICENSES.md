# Third-Party Components and Licenses

This inventory is tied to `docs/phase3-integration-audit.md` and the Phase 3 Cargo dependencies.

## Included

| Component | Pinned source | License | Use |
|---|---|---|---|
| Rook `rook-dom`, `rook-types`, `rook-physics` | `AsyncFinn/rook@81690e1c417c5c73b09e9330461990cf2bfc1985` | Apache-2.0 | Instance/Workspace tree, Roblox datatypes and Rapier-backed local physics |
| Rook notice | Same revision | Preserved in root `NOTICE` | Attribution and project independence statement |

Rook's selected crates bring a transitive dependency graph including Rook terrain/content/reflection, glam, rbx types, Rapier, Rayon, wgpu-independent asset codecs and related crates. The exact resolved set must be generated from `native/Cargo.lock` and checked by an SPDX/license scanner before distribution. This document does not claim that the complete transitive-license scan has passed.

## Audited, not included

| Component | Revision | License | Decision |
|---|---|---|---|
| rbx-native | `chteau/rbx-native@1862406a8de08cbe0b3bd73124f1fb2ee0bc80bc` | MIT at repository root; vendored/embedded components have separate notices | No crate included: DOM, formats, simulation, Luau, mesh and renderer overlap or depend on its competing custom runtime. See the audit document. |

Do not treat a repository root license as the license for every vendored, embedded, or transitive dependency. Preserve upstream license texts and notices for any later addition.
