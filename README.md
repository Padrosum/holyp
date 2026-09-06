# HolyP

<p align="center">
  <img src="share/logo.png" alt="HolyP logo" width="192">
</p>

A HolyC bytecode virtual machine for GNU/Linux, written in Rust.

`holyp` compiles a `.HC` file to stack bytecode and runs it immediately. There is no `main` — top-level statements execute in order, the same way TempleOS treats a HolyC file as a script.

```holyc
"Hello from HolyC on GNU/Linux!\n";
Print("2`10 = %d\n", 2`10);
```

```bash
holyp hello.HC
```

This is **not** a TempleOS emulator and **not** a QEMU wrapper. It is a language VM: lexer → parser → compiler → interpreter.

[Türkçe](#türkçe)

## Status

**v1.6** — HolyC subset, nested functions, `#exe {}`, Unix argv/stdio, directories, prelude, and first-party [`tools/`](tools/). Source of the README subset is stable across 1.x; bytecode is not frozen.

| | |
|---|---|
| Host | GNU/Linux x86_64 and AArch64 (CI); macOS / Windows optional |
| Model | Stack bytecode VM (`match` dispatch / LLVM jump table) |
| JIT / native codegen | No; the interpreter is the source of truth |
| TempleOS kernel / graphics / DolDoc | Out of scope |

## Install

Needs a recent Rust toolchain ([rustup](https://rustup.rs/) or your distro’s `rustc` / `cargo`).

```bash
git clone https://github.com/Padrosum/holyp.git
cd holyp
cargo install --path .
```

`cargo install` puts the binary in `~/.cargo/bin`. Distro `cargo` (no rustup) often does **not** add that directory to `PATH`. Either:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

or install into a directory you already use:

```bash
cargo install --path . --root ~/.local
```

Arch: a [`PKGBUILD`](PKGBUILD) is in the repo (`makepkg -si` from a snapshot). crates.io: `cargo install holyp` once the crate is published.

Or run without installing:

```bash
cargo run --release -- examples/hello.HC
```

A bilingual HolyC tutorial (what the language is, types, Print sugar, functions, control flow, pointers, classes, `try`/`catch`, CLI) is in [`USAGE.md`](USAGE.md).

## Usage

```text
holyp                      # REPL (last value is `ans`)
holyp <file.HC> [args...]  # compile and run (script argc/argv)
holyp <file.HC> -- a b     # same; `--` ends flags
holyp -e '<code>'          # eval a snippet
holyp --bytecode file.HC   # dump bytecode (stack-effect comments)
holyp --ast file.HC        # dump the AST
holyp --debug file.HC      # step debugger
holyp test <dir>           # run *.HC files in a directory
holyp bench [file.HC ...]  # time compile+run (default: examples)
holyp -h | --help
holyp -V | --version
```

`#include "other.HC"` is resolved next to the including file, then along `HOLYP_PATH`, `$XDG_DATA_HOME/holyp`, `~/.local/share/holyp`, and the shipped `prelude/` directory. Duplicate includes are skipped.

Errors print a source snippet and a caret at the column:

```text
error: unexpected token Semicolon
 --> file.HC:1:8
  |
1 | I64 x = ;
  |        ^
```

`holyp test` treats leading `// expect:` / `// error:` / `// args:` / `// stdin:` comments as the expected stdout, error substring, script arguments, and stdin (`\n` in `stdin:` becomes a newline). A sibling `file.HC.out` is used as a golden file. The 1.x bar lives in [`compat/`](compat/); see [`COMPAT.md`](COMPAT.md). First-party tools: [`tools/`](tools/).

`holyp bench` compiles once, then runs the script repeatedly with captured stdout. Dispatch is a Rust `match` on a `Copy` `Op` (LLVM jump table), not a Cranelift JIT.

Man page: [`share/man/man1/holyp.1`](share/man/man1/holyp.1). Completions: [`share/completions/`](share/completions/). Logo: [`share/logo.png`](share/logo.png).

## Example

```holyc
U0 Greet(U8 *name = "world")
{
  "Hello, %s!\n", name;
}

I64 Sum(...)
{
  I64 i, tot = 0;
  for (i = 0; i < argc; i++)
    tot += argv[i];
  return tot;
}

Greet;
Greet("Alihan");
Print("Sum = %d\n", Sum(1, 2, 3, 4, 5));

if (13 <= 16 < 20)
  "teen-ager range works\n";
```

More programs live in [`examples/`](examples/). Tutorial: [`USAGE.md`](USAGE.md).

```bash
holyp examples/hello.HC
holyp examples/fib.HC
holyp examples/fizzbuzz.HC
holyp examples/types.HC
holyp examples/control.HC
holyp examples/switch.HC
holyp examples/defaults.HC
holyp examples/math.HC
holyp examples/class.HC
holyp examples/try.HC
holyp examples/memory.HC
holyp examples/stdlib.HC
```

## Language subset

HolyC as specified by TempleOS. The pieces below are implemented.

- Types: `U0`, `I8`/`U8` … `I64`/`U64`, `F64`, `Bool`, `char`
- Values extended to 64-bit on use; stores truncate (`I8 x = 0x12345678` → `0x78`)
- Top-level execution (no required `Main`)
- Functions, default arguments (`Add(, 4)`), variadic `...` with `argc` / `argv`
- Nested functions that read and write enclosing locals
- Calls without parentheses when all args are defaulted (`Greet;`)
- Function pointers: `&Fn` stored in an `I64` and called as `fp(args)`
- Forward declarations that bind to a later body; `public` / `extern` are accepted and ignored
- `"fmt", args;` → `Print`; `'\n';` → `PutChars`
- Arithmetic, bitwise ops, `` ` `` power, `&&` / `||` / `^^`
- Chained comparisons: `13 <= age < 20`
- `if` / `else`, `while`, `do`/`while`, `for`, `goto` / labels, `break`
- `switch` / `case` / `default`, implicit cases, ranges `case 4...7:`, sub-switch `start:` / `end:` (`break` still runs `end:`)
- `try` / `catch` / `throw` with `except_ch` / `catch_except` (and `Fs->except_ch`)
- Arrays, `class` / `union` with field access
- Address-of (`&`) for locals, globals, and array decay (`I64 *p = a`)
- Dereference and indexing: `*p`, `p[i]`, `p += 1` (stride = pointee size); postfix `++`/`--` on indexes and fields
- Locals/globals in frame/global byte memory; `MAlloc` returns a heap `U8*`
- String literals interned as NUL-terminated `U8*` buffers
- `MemCpy` / `MemSet` / `MSize` / `Free` on the byte heap
- Sub-int overlays on integers: `i.u16[1] = 0x9ABC`
- `sizeof(Type)` using class/union layout; `offset(Class.member)`
- `lastclass` as a default argument (class/type name of the previous argument)
- `#include "..."` with a search path (`HOLYP_PATH`, XDG/`~/.local/share/holyp`, `prelude/`)
- `#exe { }` compile-time HolyC; `StreamPrint` injects source into the compilee
- Script `argc` / `argv` from `holyp file.HC -- args` (not the same as variadic function `argc`/`argv`)
- Comments (`//`, `/* */`), hex / binary / float literals, packed char literals (`'AB'`)

### Builtins

`Print`, `PutChars`, `PutS`, `ToI64`, `ToF64`, `ToBool`, `MAlloc`, `CAlloc`, `Free`, `MSize`, `StrLen`, `StrCmp`, `StrCpy`, `StrNew`, `Abs`, `Sqrt`, `Sin`, `Cos`, `Tan`, `Floor`, `Ceil`, `Round`, `Rand`, `Seed`, `Sleep`, `Exit`, `GetChar`, `GetS`

Host ABI (stable, small): `SysOpen` / `SysClose` / `SysRead` / `SysWrite` (fds 0/1/2 are stdin/stdout/stderr), `FileRead` / `FileWrite` / `FileExists`, `Now`, `GetEnv`, `StrPrint`, `StreamPrint` (only in `#exe`), `Dir` / `IsDir` / `MkDir`.

`TRUE` / `FALSE` / `NULL` / `ON` / `OFF` are predefined.

### Prelude

Shipped as HolyC under [`prelude/`](prelude/). `#include "Prelude.HC"` pulls in:

| File | API |
|---|---|
| `String.HC` | `StrICmp`, `StrNCmp`, `Str2I64`, `StrScanI64` |
| `List.HC` | `CQue`, `QueInit` / `QueIns` / `QueRem` / `QueCnt` |
| `Hash.HC` | `HashTable`, `HashInit` / `HashAdd` / `HashFind` / `HashStr` |
| `Files.HC` | `DirLineCnt` (natives: `Dir`, `IsDir`, `MkDir`) |

### Not yet

- Inline assembly, `lock {}`
- DolDoc, graphics, sound, or any TempleOS task/window API
- `#define` (HolyC itself does not have it)

HolyC has no `continue`; use `goto`.

`try`/`catch` is simplified: an exception sets `except_ch` and is swallowed unless the catch body sets `catch_except = FALSE`.

## Architecture

```text
.HC source
    │
    ▼
 lexer  →  tokens
    │
    ▼
 parser  →  AST
    │
    ▼
 compiler  →  stack bytecode (Chunk + Op)
    │
    ▼
 VM  →  stdout
```

| Crate path | Role |
|---|---|
| `src/lexer.rs` | Tokenizer |
| `src/parser.rs` | Recursive-descent parser, HolyC precedence |
| `src/compiler.rs` | AST → bytecode, scopes, jumps |
| `src/include.rs` | `#include` search path |
| `src/layout.rs` | `class` / `union` size and field offsets |
| `src/memory.rs` | Packed pointers, heap blocks, typed load/store |
| `src/vm.rs` | Stack interpreter, frames, natives |
| `src/runtime.rs` | `Print` formatter and builtins |
| `src/repl.rs` | Interactive session, `ans` |
| `src/debug.rs` | Step debugger |
| `src/dump.rs` | AST printer, annotated bytecode |
| `src/testrun.rs` | `holyp test` runner |

`cargo test` covers lexer cases, end-to-end programs, and the [`compat/`](compat/) suite.

## Released

### v0.1 — Language core

Types, top-level execution, functions, defaults, variadic `argc`/`argv`, Print sugar, control flow, arrays, `class`, `#include`.

### v0.2 — Pointers and memory

Address-of, pointer arithmetic, byte heap (`MAlloc` / `MemCpy` / `MemSet`), interned `U8*` strings, `union`, sub-int overlays, `sizeof` / `offset`.

### v0.3 — Language completeness

`try` / `catch` / `throw`, sub-switch `start:`/`end:`, postfix `++`/`--` on indexes and fields, function pointers (`&Fn`), `lastclass`, forward declarations. Nested functions and `#exe {}` were still errors (shipped in 1.2–1.3).

### v0.4 — Tooling

REPL with persistent functions/globals and `ans`; span-accurate errors with source snippets; `--ast` and annotated `--bytecode`; step debugger (`n`/`c`/`b`/`p`/`bt`); `holyp test`; English CLI; man page and shell completions.

### v0.5 — Standard library in HolyC

HolyC prelude (`String` / `CQue` / `HashTable`); host ABI for files, time, env, and `StrPrint`; `#include` search path (`HOLYP_PATH`, XDG / `~/.local/share/holyp`, `prelude/`).

### v0.6 — Performance

`Op` is `Copy` (no clone in the interpreter loop); I64 fast path for `+` `-` `*`; interned constant names for globals; `holyp bench`. Match dispatch is the jump table — no Cranelift JIT.

### v1.0 — Compatibility bar

Documented suite in [`compat/`](compat/) (numeric, control flow, classes, heap, try); source compatibility for 1.x ([`COMPAT.md`](COMPAT.md)); CI on Linux x86_64 and AArch64, plus optional macOS and Windows hosts.

### v1.6 — Language VM as a Unix tool

Nested functions; `#exe {}` + `StreamPrint`; script `argc`/`argv` and stdin; `Dir` / `IsDir` / `MkDir`; [`tools/`](tools/); expanded `compat/`; [`PKGBUILD`](PKGBUILD).

## Roadmap

The goal is a **faithful HolyC language VM on Linux**, not a reimplementation of TempleOS.

**1.1–1.6 are shipped** (see [`ROADMAP.md`](ROADMAP.md)). Graphics, DolDoc, inline asm, and AOT ELF are a different project — not 1.x.

## Related work

- [TempleOS HolyC docs](https://tinkeros.github.io/WbTempleOS/Doc/HolyC.html) — language specification
- [Aiwnios](https://github.com/aiwnios/Aiwnios) — full HolyC compiler/runtime (C, JIT, graphics)
- [hclang](https://github.com/Ma11ock/holyc) — HolyC → LLVM

HolyP is smaller: a readable Rust VM you can run as `holyp file.HC`.

## License

[GNU GPL v3 or later](LICENSE). HolyC is the language of TempleOS, created by Terry A. Davis.

---

## Türkçe

HolyP, Rust ile yazılmış, GNU/Linux için bir HolyC bayt kodu sanal makinesidir.

`holyp` bir `.HC` dosyasını yığın bayt koduna derleyip hemen çalıştırır. Zorunlu `main` yoktur; üst düzey deyimler sırayla yürür — TempleOS’un bir HolyC dosyasını betik gibi ele almasıyla aynı model.

Bu bir TempleOS öykünücüsü veya QEMU sarmalayıcısı **değildir**. Dil VM’idir: lexer → parser → derleyici → yorumlayıcı.

### Durum

**v1.6** — HolyC alt kümesi, iç içe fonksiyonlar, `#exe {}`, Unix argv/stdio, dizinler, prelude ve [`tools/`](tools/). README’deki alt kümenin kaynağı 1.x boyunca kararlıdır; bayt kodu dondurulmaz.

| | |
|---|---|
| Konak | GNU/Linux x86_64 ve AArch64 (CI); macOS / Windows isteğe bağlı |
| Model | Yığın bayt kodu VM (`match` dağıtımı / LLVM jump table) |
| JIT / yerli kod üretimi | Yok; kaynak gerçek yorumlayıcıdır |
| TempleOS çekirdeği / grafik / DolDoc | Kapsam dışı |

### Kurulum

Güncel bir Rust araç zinciri gerekir ([rustup](https://rustup.rs/) veya dağıtımın `rustc` / `cargo` paketi).

```bash
git clone https://github.com/Padrosum/holyp.git
cd holyp
cargo install --path .
```

`cargo install` ikiliyi `~/.cargo/bin` altına koyar. Dağıtım `cargo` (rustup yok) bunu `PATH`’e eklemeyebilir: `export PATH="$HOME/.cargo/bin:$PATH"` veya `cargo install --path . --root ~/.local`. Arch: [`PKGBUILD`](PKGBUILD).

Kurmadan çalıştırmak:

```bash
cargo run --release -- examples/hello.HC
```

HolyC eğitimi (ne nedir, türler, Print şekeri, fonksiyonlar, kontrol akışı, işaretçiler, sınıflar, `try`/`catch`, komut satırı) İngilizce ve Türkçe [`USAGE.md`](USAGE.md) içindedir.

### Kullanım

```text
holyp                      # REPL (son değer `ans`)
holyp <file.HC> [args...]  # derle ve çalıştır (script argc/argv)
holyp <file.HC> -- a b     # aynı; `--` bayrakları bitirir
holyp -e '<kod>'           # bir parçayı değerlendir
holyp --bytecode file.HC   # bayt kodu dökümü
holyp --ast file.HC        # AST dökümü
holyp --debug file.HC      # adım hata ayıklayıcı
holyp test <dizin>         # dizindeki *.HC dosyalarını çalıştır
holyp bench [file.HC ...]  # derleme+çalıştırma süresi
holyp -h | --help
holyp -V | --version
```

`#include "other.HC"` önce dahil eden dosyanın yanından, sonra `HOLYP_PATH`, `$XDG_DATA_HOME/holyp`, `~/.local/share/holyp` ve gelen `prelude/` dizininden aranır. Tekrarlanan include’lar atlanır.

Hatalar kaynak satırını ve sütundaki imleci basar. `holyp test` baştaki `// expect:` / `// error:` / `// args:` / `// stdin:` yorumlarını kullanır. 1.x çubuğu [`compat/`](compat/) içindedir; bkz. [`COMPAT.md`](COMPAT.md). Eğitim: [`USAGE.md`](USAGE.md). Araçlar: [`tools/`](tools/).

### Dil alt kümesi

TempleOS HolyC belirtiminin uygulanan parçaları İngilizce bölümdeki listede. Özet:

- Türler, üst düzey yürütme, fonksiyonlar, varsayılan ve değişken argümanlar (`argc` / `argv`)
- Print şekeri, zincir karşılaştırmalar, `if` / `while` / `for` / `switch` / `goto`
- `try` / `catch` / `throw`, `class` / `union`, işaretçiler, yığın bellek
- `#include` arama yolu ve host ABI (`FileRead`, `Now`, …)
- Prelude: `StrICmp`, `CQue`, `HashTable`

Henüz yok: satır içi asm, DolDoc, grafik, `#define`. HolyC’de `continue` yoktur; `goto` kullanın. İç içe fonksiyonlar ve `#exe {}` 1.6’da var.

### Yol haritası

Amaç Linux’ta **sadık bir HolyC dil VM’i**; TempleOS’un yeniden yazımı değil. **1.1–1.6 teslim edildi** ([`ROADMAP.md`](ROADMAP.md)). Grafik, DolDoc, satır içi asm ve AOT ELF ayrı proje.

### Lisans

[GNU GPL v3 veya sonrası](LICENSE). HolyC, Terry A. Davis’in TempleOS dilidir.
