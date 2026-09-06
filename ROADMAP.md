# Roadmap

HolyP is a **HolyC language VM** for GNU/Linux: lexer → parser → stack bytecode → interpreter. It is not a TempleOS emulator.

This is the one roadmap. [Türkçe](#türkçe) follows. Related: [`README.md`](README.md), [`COMPAT.md`](COMPAT.md), [`USAGE.md`](USAGE.md).

**v1.6** shipped the 1.x line below. Versions after 1.0 stay **source-compatible** for the README subset unless a major bump says otherwise. Bytecode is not frozen.

```text
shipped ──► 1.1 harden the bar
            1.2 language + prelude
            1.3 compile-time HolyC
            1.4 Unix process (argv, stdio)
            1.5 directories
            1.6 first-party tools in HolyC
            │
            └── 1.x remains an interpreter

not this project ──► Gr* / DolDoc / inline asm / AOT ELF
```

## Done (v0.1 – v1.6)

| Version | What shipped |
|---|---|
| 0.1 | Types, top-level script, functions, Print sugar, control flow, `class`, `#include` |
| 0.2 | Pointers, heap, `union`, overlays, `sizeof` / `offset` |
| 0.3 | `try`/`catch`, sub-switch, `&Fn`, `lastclass` |
| 0.4 | REPL, debugger, `--ast` / `--bytecode`, `holyp test`, man page |
| 0.5 | Prelude in HolyC, host ABI, include search path |
| 0.6 | `Op` is `Copy`, I64 fast path, interned names, `holyp bench` |
| 1.0 | First [`compat/`](compat/) bar, [`COMPAT.md`](COMPAT.md), CI |
| **1.1** | Expanded `compat/`, install notes, [`PKGBUILD`](PKGBUILD), crate metadata for crates.io |
| **1.2** | Nested functions (parent locals), `Str2I64` / `StrScanI64`, REPL `#include` |
| **1.3** | `#exe {}` on the same VM; `Print` at compile time; `StreamPrint` injects source |
| **1.4** | `holyp file.HC -- args`, script `argc`/`argv`, stdin (`GetChar` / `GetS`), fds 0/1/2 |
| **1.5** | `Dir` / `IsDir` / `MkDir`, prelude `Files.HC` |
| **1.6** | [`tools/`](tools/) (`wc`, `uniq`, `env`, `cat`) with `holyp test tools` |

## Now

Maintenance on 1.x: keep clippy `-D warnings` and `holyp test compat` / `holyp test tools` green. Publish `holyp` to [crates.io](https://crates.io/) when a crates.io token is available (`cargo publish`). Optional AUR upload of the [`PKGBUILD`](PKGBUILD).

TempleOS userland still will not run. That is not a 1.x bug.

## Not this project

Interesting, and a different repo if they happen.

| Idea | Why it is out |
|---|---|
| Software framebuffer + `Gr*` | Windowing / graphics, not the language |
| DolDoc renderer | Document OS, not the VM |
| Inline x86_64 assembler | Kernel / JIT surface; the interpreter is the source of truth |
| `holyp build` → ELF | AOT is a compiler product; this one ships bytecode + a `match` dispatch |
| `#define` | HolyC does not have it |
| `continue` | HolyC does not have it; use `goto` |
| Sockets / HTTP / a package manager | Not required for the language VM |

A 2.0 would only exist if the **language VM** itself needed a break (bytecode as a supported artifact, or a second backend). That is not scheduled.

## How to pick work

1. Does it make more existing HolyC **source** run the same way? Do it in 1.x.
2. Does it need a screen, a window, or machine code? Stop; that is the table above.
3. Does it break 1.0 stdout / errors for the README subset? It is a bug, not a milestone.

---

## Türkçe

# Yol haritası

HolyP, GNU/Linux için bir **HolyC dil VM’idir**. TempleOS öykünücüsü değildir.

**v1.6** aşağıdaki 1.x hattını teslim etti. 1.0’dan sonrası, major sürüm demedikçe README alt kümesi için **kaynak uyumlu** kalır.

```text
bitti ──► 1.1 çubuğu sertleştir
          1.2 dil + prelude
          1.3 derleme zamanı HolyC
          1.4 Unix süreci (argv, stdio)
          1.5 dizinler
          1.6 HolyC ile birinci parti araçlar
          │
          └── 1.x yorumlayıcı olarak kalır

bu proje değil ──► Gr* / DolDoc / satır içi asm / AOT ELF
```

## Bitti (v0.1 – v1.6)

İngilizce tablodaki sürümler: dil çekirdeği, işaretçiler, araçlar, prelude, `compat/`, iç içe fonksiyonlar, `#exe {}`, script `argc`/`argv` + stdin, dizinler, [`tools/`](tools/).

## Şimdi

1.x bakımı: clippy ve `holyp test compat` / `tools` yeşil kalsın. crates.io jetonu olunca `cargo publish`. İsteğe bağlı AUR: [`PKGBUILD`](PKGBUILD).

TempleOS kullanıcı alanı yine çalışmaz; 1.x hatası değildir.

## Bu proje değil

İngilizce tablodaki maddeler: `Gr*`, DolDoc, satır içi asm, AOT ELF, `#define`, `continue`, soket/HTTP.

2.0 ancak **dil VM’inin** kırılması gerekirse olur. Planlı değil.
