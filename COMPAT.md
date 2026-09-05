# Compatibility (1.x)

HolyP 1.x guarantees **source compatibility** for the HolyC subset documented in the README. A program that runs on 1.0 keeps the same observable behavior on later 1.x releases: stdout, return values, and reported errors for that subset.

Bytecode is **not** frozen. `Op` layouts, packed-pointer bits, and `Chunk` encoding may change without a major version bump. Recompile from source.

## Suite

[`compat/`](compat/) is the bar. `cargo test` runs it, and so does:

```bash
holyp test compat
```

| File | Covers |
|---|---|
| `numeric.HC` | Integer arithmetic, `Print` |
| `control.HC` | `while`, `switch` / `case` ranges |
| `class.HC` | `class` fields, `sizeof`, `offset` |
| `heap.HC` | `MAlloc` / `MemSet` / `MSize` / `Free`, pointers |
| `try.HC` | `try` / `catch` / `throw`, `except_ch` |

Each file starts with `// expect:` and the expected stdout (trailing newline ignored).

## What 1.x will not break

- Top-level script execution (no required `Main`)
- Types, functions, defaults, `argc`/`argv`, Print sugar
- Control flow listed in the README, including sub-switch `start:`/`end:`
- Frame/global byte memory, heap pointers, interned `U8*` strings
- `#include` search path and the host ABI names (`SysOpen`, `FileRead`, `Now`, …)
- Prelude APIs in `prelude/` (`CQue`, `HashTable`, `StrICmp`, …)

## What may still change in 1.x

- Anything under **Later** in the README (graphics, DolDoc, inline asm, AOT ELF)
- Nested functions and `#exe {}` (still errors)
- `#define` (HolyC does not have it)
- Exact error wording, except that existing `// error:` fixtures keep matching
- Performance and internal bytecode

## Hosts

CI runs on Linux x86_64 and AArch64. macOS and Windows are optional hosts for the same language VM; there is no TempleOS kernel on any of them.
