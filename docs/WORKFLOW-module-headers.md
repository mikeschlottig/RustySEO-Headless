# Workflow — module headers (ARD-001)

The header at the top of each code file is the documentation of that file. `docs/MODULES.md` is built from the
headers, and CI fails when they disagree with the repository.

## Every change

```bash
# 1. change the code; update the header of every file whose purpose, inputs, outputs or side effects moved
# 2. regenerate the reference
python3 scripts/docs_sync.py            # -> docs/MODULES.md
# 3. gate (the same command CI runs)
python3 scripts/docs_sync.py --check    # exit 0 = in step
```

Commit the code, the header and `docs/MODULES.md` together. `python3 scripts/docs_sync.py --list` prints every file
with its one-line summary, a map of the whole codebase.

## Writing a header

| Line | Content |
|---|---|
| 1 | What the file is for, in one line. It becomes the summary column of `MODULES.md`. |
| then | Inputs → outputs; side effects (network, database, filesystem, Tauri commands, stores, or none); key exports; an invariant the code relies on. |

Forms:
- Rust: `//!` lines at the top, after any `#![…]` attributes.
- TS/TSX/JS: a leading `/** … */` block, above `"use client"`, `// @ts-nocheck` and any imports. A comment above the
  directive is allowed, and the pragma keeps working.

Cite repo files by their path from the repo root (`src/db.rs`). The gate checks that every cited path exists, so a
rename fails in every header that still uses the old name. Prose that joins a top-level directory name and another
word with a slash reads as a path. Write "x and y" instead.

## What the gate reports

| Line | Meaning | Fix |
|---|---|---|
| `no header      <file>` | a code file with no header | write one |
| `cites missing  <file>: <path>` | the header names a repo path that is not there | correct the header, or restore the path |
| `stale          docs/MODULES.md` | headers changed since the last generate | `python3 scripts/docs_sync.py` |

The tool is vendored from `~/_hub/scripts/docs_sync_V-0.01.py`. Its settings live in `docs-sync.toml`.
