# Compatibility (1.x)

HolyP 1.x guarantees **source compatibility** for the HolyC subset documented in the README. A program that ran on 1.0 keeps the same observable behavior on later 1.x releases for that subset. Features added in 1.2–1.10 (`#exe`, nested functions, script `argc`/`argv`, `Dir`, class methods, `?:`, …) are also frozen once present.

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
| `defaults.HC` | Default / skipped arguments |
| `chain.HC` | Chained comparisons |
| `lastclass.HC` | `lastclass` default |
| `nested.HC` | Nested functions |
| `exe.HC` | `#exe { Print }` |
| `args.HC` | Script `argc` / `argv` (`// args:`) |
| `dirs.HC` | `IsDir` |
| `glob.HC` | `Dir("compat/*.HC")` |
| `files.HC` | `FileCopy` / `FileSize` / `FileDel` |
| `methods.HC` | Class member functions, `this` |
| `ternary.HC` | `?:` |
| `aliases.HC` | `I32i` |
| `assert.HC` | `#assert`, `#help_index` |
| `hash.HC` | `HashGrow` / `HashRem` |
| `include.HC` | `#include` |
| `goto.HC` | `goto` instead of `continue` |
| `ptrtypes.HC` | Sign and `F64` through pointers, arrays and class fields |
| `fastpath.HC` | Narrow types, NaN compares, pointers and calls the VM runs on its fast path |
| `strlit.HC` | String literal reuse, C-like mutation persistence, `Free(literal)`, `StrCpy`, variadics |

Each file starts with `// expect:` (and optional `// args:` / `// stdin:`) and the expected stdout (trailing newline ignored).

## What 1.x will not break

- Top-level script execution (no required `Main`)
- Types, functions, defaults, function `argc`/`argv`, Print sugar
- Nested functions, `#exe {}` / `StreamPrint`
- Script `argc`/`argv`, `GetChar` / `GetS`
- Control flow listed in the README, including sub-switch `start:`/`end:`
- Frame/global byte memory, heap pointers, interned `U8*` strings (each string literal constant is allocated once per chunk and reused as in C: writing into a literal mutates that buffer and persists for later evaluations of the same literal; calling `Free()` on a literal invalidates the freed pointer and causes later evaluations of that literal to allocate a fresh copy)
- `#include` search path (including the embedded prelude) and the host ABI names (`SysOpen`, `FileRead`, `Now`, `Dir`, `Del`, `Copy`, …)
- Prelude APIs in `prelude/` (`CQue`, `HashTable`, `StrICmp`, `Str2I64`, `DirLineCnt`, `HashRem`, …)

## What may still change in 1.x

- Anything under **Not this project** in [`ROADMAP.md`](ROADMAP.md) (graphics, DolDoc, inline asm, AOT ELF)
- `#define` (HolyC does not have it)
- Exact error wording, except that existing `// error:` fixtures keep matching
- Performance and internal bytecode

## Hosts

CI runs on Linux x86_64 and AArch64. macOS and Windows are optional hosts for the same language VM; there is no TempleOS kernel on any of them.
