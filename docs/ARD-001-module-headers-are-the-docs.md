# ARD-001 — Module headers are the docs; the docs are generated and gated

2026-12-01 · Operations Manager (Claude), direction from Mike · status: **proposed** (branch `dev`)

## Context

Mike, 2026-12-01: apply the module-header standard first adopted in r2-backup-atlas (its ARD-007) to this repo. The
standard comes from Tim Peters' `doctest` (Python, 2001): documentation that a machine checks cannot silently go stale.

Measured at `a6361e2` (branch `feature/crawl-modes`): 105 Rust files in scope; 4 had a `//!` module header, 99 had
none, 2 are empty.

## Decision

1. **Every `.rs` file in `src/` opens with a `//!` header** (inner doc comment, after any `#![…]` attributes). Line 1:
   what the file is for, one line. Then, where they apply: inputs → outputs, side effects (HTTP, SQLite, filesystem,
   clipboard, spawned processes), key items, and invariants the code relies on.
2. **`docs/MODULES.md` is generated** from the headers by `scripts/docs_sync.py` and never edited by hand.
3. **The gate:** `python3 scripts/docs_sync.py --check` exits 1 on a missing header, a header citing a repo path
   that does not exist, or a stale `docs/MODULES.md`. It runs in CI (`.github/workflows/docs-sync.yml`) on every push
   and pull request.
4. **Where a function has no I/O, prefer a runnable example** in its `///` doc; `cargo test` runs it as a doctest.
   None were added in this pass. The crate is a binary (`src/main.rs`, no `lib.rs`), and rustdoc runs doctests only for
   library crates. Examples first need a `lib.rs` split.
5. Scope and exclusions live in `docs-sync.toml`. `check_offset.rs` is a loose scratch file at the root, not part of
   the crate.

## How this pass was done

Haiku 5.5 agents wrote 99 headers in two batches, after reading each file in full. Each edit was insert-only at the
top of the file, and `verify_header_diff_V-0.01.py` checked every diff: 0 lines removed, 1 hunk per file, at the top,
comment lines only. `cargo check` passed with the same 4 warnings before and after. A sample of headers was checked by
hand against the code, claim by claim.

## Reversal

Delete `.github/workflows/docs-sync.yml`. The headers remain valid documentation without the gate.
