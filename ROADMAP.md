# Roadmap

HolyP is a **HolyC language VM** for GNU/Linux: lexer → parser → stack bytecode → interpreter. It is not a TempleOS emulator.

[Türkçe](#türkçe) follows. Related: [`README.md`](README.md), [`COMPAT.md`](COMPAT.md), [`USAGE.md`](USAGE.md).

1.x stays **source-compatible** for the README subset. Bytecode is not frozen.

```text
shipped ──► 1.10 Veronica (1.7–1.10 in one drop)
            │
            └── 1.x remains an interpreter; next is maintenance

not this project ──► Gr* / DolDoc / inline asm / AOT ELF / sockets
```

## Done

| Version | What shipped |
|---|---|
| 0.1–1.0 | Language core, pointers, `try`, tooling, prelude, `compat/` bar |
| 1.2 | Nested functions, `Str2I64` / `StrScanI64`, REPL `#include` |
| 1.3 | `#exe {}` + `StreamPrint` |
| 1.4 | Script `argc`/`argv`, `GetChar`/`GetS`, fds 0/1/2 |
| 1.5 | `Dir` / `IsDir` / `MkDir` |
| 1.6 | [`tools/`](tools/) + `holyp test tools` |
| **1.10 Veronica** | Embedded prelude; `Del`/`Copy`/`Move`/`RmDir`/`FileSize`; `Dir` glob; `?:`; `*i` aliases; `#assert` / `#help_*`; class methods + `this`; `HashGrow` / `HashRem`; wc/cat stdin |

## Now

Maintenance. Publish to crates.io / AUR when tokens exist. Widen `compat/`. Do not start graphics.

## Not this project

| Idea | Why it is out |
|---|---|
| Software framebuffer + `Gr*` | Windowing / graphics, not the language |
| DolDoc renderer | Document OS, not the VM |
| Inline x86_64 assembler | Interpreter stays the source of truth |
| `holyp build` → ELF | AOT is a different product |
| Sockets / HTTP / a package manager | Not required to be a HolyC VM |
| `#define` / `continue` | HolyC does not have them |

A 2.0 would only exist if the **language VM** itself needed a break. That is not scheduled.

## How to pick work

1. Does a **installed** `holyp` fail at something the git tree can do? Bug.
2. Does more HolyC **source** compile without a screen? Language / prelude.
3. Screen, window, or machine code? Stop.
4. Break 1.0 stdout for the README subset? Bug, not a milestone.

---

## Türkçe

# Yol haritası

HolyP bir **HolyC dil VM’idir**, TempleOS öykünücüsü değil.

```text
teslim ──► 1.10 Veronica (1.7–1.10 tek drop)
           │
           └── 1.x yorumlayıcı; sırada bakım

bu proje değil ──► Gr* / DolDoc / satır içi asm / AOT ELF / soket
```

**Veronica (1.10) teslim:** gömülü prelude, dosya ops + glob, `?:`, `*i`, `#assert`, class metodları, hash büyüme/`HashRem`, wc/cat stdin.

Sırada bakım. crates.io / AUR token olunca. Grafik yok.

## Bu proje değil

`Gr*`, DolDoc, satır içi asm, AOT ELF, soket/HTTP, `#define`, `continue`. 2.0 planlı değil.
