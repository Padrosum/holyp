# Roadmap

HolyP is a **HolyC language VM** for GNU/Linux: lexer → parser → stack bytecode → interpreter. It is not a TempleOS emulator.

Current release: **1.10.0 Veronica** (`v1.10.0`). [Türkçe](#türkçe) follows. Related: [`README.md`](README.md), [`COMPAT.md`](COMPAT.md), [`USAGE.md`](USAGE.md).

1.x stays **source-compatible** for the README subset. Bytecode is not frozen.

```text
now ──► 1.10.0 Veronica (shipped)
        maintenance: crates.io / AUR / more compat
        │
        └── 1.x remains an interpreter

not this project ──► Gr* / DolDoc / inline asm / AOT ELF / sockets
```

## Veronica (1.10) — what actually landed

1.7–1.10 were implemented in one drop and tagged `v1.10.0`.

| Plan | Shipped |
|---|---|
| **1.7** Install actually works | Prelude files are `include_str!`’d into the binary. `#include "Prelude.HC"` works after `cargo install` with no git tree and no `CARGO_MANIFEST_DIR`. CI job `cargo-install prelude` proves it. [`PKGBUILD`](PKGBUILD) tracks `v1.10.0` and installs prelude + man + completions |
| **1.8** Filesystem for tools | Natives `Del` / `Copy` / `Move` / `RmDir` / `FileSize`. `Dir("*.HC")` globs one directory; `Dir(path, TRUE)` recurses. `tools/wc.HC` and `tools/cat.HC` read stdin when `argc` is 0. `compat/files.HC` / `compat/glob.HC` do not hard-code `/tmp` |
| **1.9** Leftover HolyC | Ternary `?:`. Aliases `I8i`…`U64i`. `#assert` (const-fold when possible). `#help_index` / `#help_file` ignored. Class member functions with implicit `this` and bare field names inside the method. `for (; i < n; i++)` parses |
| **1.10** Prelude that does not stall | `HashGrow` when load is high; `HashRem` (tombstones). `StrLastOcc` / `StrNCpy`. `Files.HC` wrappers (`EnsureDir`, `FileCopy` / `FileMove` / `FileDel`). `compat/hash.HC` fills past the initial cap |

Also: [`compat/`](compat/) is 22 files; `holyp test tools` includes stdin wc.

## Now

No 1.11 language milestone is scheduled. Remaining product work, in order:

1. Publish `holyp` 1.10.x to [crates.io](https://crates.io/) when a token exists (`cargo install holyp` is still not live)
2. Upload the [`PKGBUILD`](PKGBUILD) to the AUR; replace `sha256sums=('SKIP')` with the tagged tarball hash
3. Widen `compat/` when a real HolyC source needs one more host name or a parser hole

Do not start graphics.

## Earlier releases

| Version | What shipped |
|---|---|
| 0.1–1.0 | Language core, pointers, `try`, tooling, prelude, `compat/` bar |
| 1.2 | Nested functions, `Str2I64` / `StrScanI64`, REPL `#include` |
| 1.3 | `#exe {}` + `StreamPrint` |
| 1.4 | Script `argc`/`argv`, `GetChar`/`GetS`, fds 0/1/2 |
| 1.5 | `Dir` / `IsDir` / `MkDir` |
| 1.6 | [`tools/`](tools/) + `holyp test tools` |
| **1.10 Veronica** | Table above |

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

1. Does an **installed** `holyp` fail at something the git tree can do? Bug.
2. Does more HolyC **source** compile without a screen? Language / prelude.
3. Screen, window, or machine code? Stop.
4. Break 1.0 stdout for the README subset? Bug, not a milestone.

---

## Türkçe

# Yol haritası

HolyP bir **HolyC dil VM’idir**, TempleOS öykünücüsü değil. Güncel sürüm: **1.10.0 Veronica** (`v1.10.0`).

```text
şimdi ──► 1.10.0 Veronica (teslim)
          bakım: crates.io / AUR / daha fazla compat
          │
          └── 1.x yorumlayıcı

bu proje değil ──► Gr* / DolDoc / satır içi asm / AOT ELF / soket
```

## Veronica’da gerçekten ne indi

1.7–1.10 tek drop, etiket `v1.10.0`.

| Plan | Teslim |
|---|---|
| **1.7** Kurulum | Prelude ikiliye gömülü. `cargo install` sonrası `#include "Prelude.HC"` git ağacı istemez. CI `cargo-install prelude`. PKGBUILD `v1.10.0` + prelude/man/completions |
| **1.8** Dosya ops | `Del` / `Copy` / `Move` / `RmDir` / `FileSize`; glob; wc/cat stdin |
| **1.9** Kalan HolyC | `?:`, `I8i`…`U64i`, `#assert`, `#help_*`, class metodları + `this`, boş `for` init |
| **1.10** Prelude | Hash büyüme + `HashRem`, `StrLastOcc` / `StrNCpy`, `Files.HC` sarmalayıcıları |

`compat/` 22 dosya.

## Şimdi

1.11 dil kilometre taşı yok. Sırada: crates.io (token yok, `cargo install holyp` henüz canlı değil), AUR + gerçek checksum, gerekirse daha fazla `compat/`. Grafik yok.

## Bu proje değil

`Gr*`, DolDoc, satır içi asm, AOT ELF, soket/HTTP, `#define`, `continue`. 2.0 planlı değil.
