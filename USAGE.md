# HolyP usage — a HolyC tutorial

HolyP is a **HolyC language VM** for GNU/Linux. It compiles a `.HC` file to stack bytecode and runs it immediately. It is not a TempleOS emulator and not a QEMU wrapper.

This file is a tutorial for the HolyC subset HolyP implements. The English half comes first; [Türkçe](#türkçe) follows.

Related: [`README.md`](README.md) (project overview), [`COMPAT.md`](COMPAT.md) (1.x compatibility bar), [`ROADMAP.md`](ROADMAP.md), [`examples/`](examples/).

```bash
holyp examples/hello.HC
# or without installing:
cargo run --quiet -- examples/hello.HC
```

---

## What is HolyC?

HolyC is the language of [TempleOS](https://tinkeros.github.io/WbTempleOS/Doc/HolyC.html), created by Terry A. Davis. It looks like C, but a source file is a **script**: there is no required `main`. Top-level statements run from top to bottom as soon as the file is compiled.

HolyC is not C. Notable differences that matter here:

- No `#define` and no `continue` (use `goto`).
- A string statement is a print: `"hello\n";` calls `Print`.
- A character statement is `PutChars`: `'\n';`.
- Functions may be called without parentheses when every argument has a default: `Greet;`.
- Power is the backtick: `2`10` is 1024.
- Comparisons may chain: `13 <= age < 20`.
- `switch` has range cases (`case 2...4:`) and optional `start:` / `end:` blocks.

HolyP implements a documented subset of that language (v1.10 Veronica). Graphics, DolDoc, the TempleOS kernel, and inline assembly are out of scope.

## What is HolyP?

A pipeline:

```text
.HC source → lexer → parser → compiler → stack bytecode → VM → stdout
```

You write HolyC, run `holyp file.HC`, and the interpreter prints to stdout. Bytecode is an implementation detail; it is not frozen across 1.x. The **source** subset in the README is the compatibility bar.

## First program

```holyc
"Hello from HolyC on GNU/Linux!\n";
Print("2`10 = %d\n", 2`10);
```

Save as `hello.HC` and run `holyp hello.HC`.

- `"…";` is Print sugar: the first string is the format (or the whole message).
- `Print("fmt", args…)` is the explicit form.
- `` ` `` is exponentiation, not a string delimiter.

## Types and values

| Type | Meaning |
|---|---|
| `U0` | void (no value) |
| `I8` `I16` `I32` `I64` | signed integers |
| `U8` `U16` `U32` `U64` | unsigned integers |
| `F64` | 64-bit float |
| `Bool` | `TRUE` / `FALSE` (also `ON` / `OFF`) |
| `U8 *` | C string or byte pointer (`NULL` is predefined) |

Values are widened to 64-bit when used. **Stores truncate** to the declared width:

```holyc
I8 tiny = 0x12345678;   // kept as 0x78
```

Literals: decimal `42`, hex `0x2A`, binary `0b1010`, floats `3.14`, chars `'A'`, packed chars `'AB'`, strings `"hi"`. TempleOS integer aliases `I8i` … `U64i` are the same widths as `I8` … `U64`.

The ternary operator is C-shaped: `cond ? a : b`.

See [`examples/types.HC`](examples/types.HC).

## Printing

| Form | What it does |
|---|---|
| `"hello\n";` | `Print` of a literal |
| `"n=%d\n", n;` | `Print` with arguments after the format |
| `Print("n=%d\n", n);` | same, explicit |
| `'\n';` | `PutChars` (packed character) |

Format specifiers: `%d` / `%n` / `%i` (signed), `%u`, `%x` / `%X`, `%c`, `%s`, `%f` / `%g` (optional precision), `%e`, `%p`, `%%`.

## Functions

```holyc
U0 Greet(U8 *name = "world")
{
  "Hello, %s!\n", name;
}

Greet;           // all defaults → no parentheses needed
Greet("Alihan");
```

- Return type first, then the name, then parameters.
- Default arguments: omitted positions keep the default. A **skipped** argument is an empty slot: `Add(, 8)` uses the default for the first parameter and `8` for the second.
- Variadic: `I64 Sum(...)` with `argc` / `argv`.
- `public` and `extern` are accepted and ignored.
- Forward declarations bind to a later body.
- Nested functions may read and write enclosing locals (see [`examples/nested.HC`](examples/nested.HC)).
- Function pointers: `I64 fp = &Add; fp(2, 40);`

See [`examples/defaults.HC`](examples/defaults.HC) and [`examples/features.HC`](examples/features.HC).

## Control flow

`if` / `else`, `while`, `do`/`while`, `for`, `break`, `goto` / labels.

**There is no `continue`.** To skip the rest of a loop body, jump to a label at the end of the iteration (or restructure the `if`).

```holyc
I64 i;
for (i = 0; i < 5; i++) {
  if (i == 2)
    goto skip;
  Print("%d\n", i);
skip:
}
```

See [`examples/control.HC`](examples/control.HC).

## `switch`

```holyc
switch (k) {
  case 0: "zero\n"; break;
  case 1: "one\n"; break;
  case 2...4: "small\n"; break;   // inclusive range
  case 5:
  case 6: "five-or-six\n"; break;
  default: "other\n";
}
```

Sub-switch: `start:` runs on the way in; `end:` runs on the way out (including after `break`). See [`examples/switch.HC`](examples/switch.HC) and [`examples/lang.HC`](examples/lang.HC).

## Operators

Arithmetic `+ - * / %`, bitwise `& | ^ ~ << >>`, logical `&& || ^^`, unary `!`, comparisons, assignment, postfix/prefix `++` `--`.

Power: `` 2`10 ``.

Chained comparison is one expression: `13 <= age < 20` is true when `age` is 13 through 19.

See [`examples/bitwise.HC`](examples/bitwise.HC) and [`examples/math.HC`](examples/math.HC).

## Pointers, arrays, heap

```holyc
I64 x = 7;
I64 *p = &x;
*p = 11;          // x is now 11

I64 a[4];
I64 *q = a;       // array decays to pointer
q += 2;           // stride is sizeof(I64)

U8 *s = MAlloc(32);
MemCpy(s, "HolyC", 5);
s[5] = 0;
Free(s);
```

- Locals and globals live in frame / global byte memory.
- `MAlloc` / `CAlloc` return a heap `U8*`. Pair with `Free`. `MSize` reports the block size.
- Indexing and `p += 1` use the **pointee** size as stride.
- `union` overlays fields on the same bytes. Integers also have sub-int overlays: `n.u16[1] = 0x9ABC`.
- `sizeof(Type)` and `offset(Class.member)` follow class/union layout.

See [`examples/memory.HC`](examples/memory.HC).

## `class` and `lastclass`

```holyc
class Point {
  I64 x;
  I64 y;
  I64 Len2()
  {
    return x * x + y * y;   // bare `x` is `this->x`
  }
};

U0 Show(Point *p, U8 *name = lastclass)
{
  Print("%s (%d, %d)\n", name, p->x, p->y);
}

Point q;
q.x = 3;
q.y = 4;
Show(&q);                 // name is "Point"
Print("len2=%d\n", q.Len2);
```

Member functions take an implicit `this` (`Point *`). Call them as `obj.Method` / `obj.Method()` or `ptr->Method()`. `lastclass` as a default argument is the type name of the **previous** argument. See [`examples/class.HC`](examples/class.HC).

## Exceptions

```holyc
try {
  throw 7;
} catch {
  Print("caught except_ch=%d\n", except_ch);
}
```

`throw` sets `except_ch` (also `Fs->except_ch`). The catch body **swallows** the exception unless it sets `catch_except = FALSE` (to rethrow). This is a simplified HolyC model, not a full TempleOS task exception.

See [`examples/try.HC`](examples/try.HC).

## `#include` and the prelude

```holyc
#include "lib_add.HC"
#include "Prelude.HC"
```

Search order: directory of the including file, then `HOLYP_PATH`, `$XDG_DATA_HOME/holyp`, `~/.local/share/holyp`, `/usr/share/holyp`, the shipped `prelude/` directory, and the **prelude files embedded in the binary**. Duplicate includes are skipped. `cargo install` is enough for `#include "Prelude.HC"`.

`#include "Prelude.HC"` pulls in case-insensitive / bounded string compare, `StrLastOcc` / `StrNCpy`, intrusive queues (`CQue`), a hash table that **grows** (`HashAdd` / `HashFind` / `HashRem`), and thin file wrappers. `start` is a **keyword** (sub-switch); do not use it as a field name — the prelude uses `beg`.

`#assert expr` is a compile-time check when `expr` is a constant; otherwise it becomes a runtime throw. `#help_index` and `#help_file` are ignored (TempleOS doc noise).

Host ABI (files, time, environment, dirs): `FileRead` / `FileWrite` / `FileExists` / `FileSize`, `Del` / `Copy` / `Move` / `RmDir`, `Now`, `GetEnv`, `StrPrint`, `Dir` / `IsDir` / `MkDir`, plus `SysOpen` / `SysClose` / `SysRead` / `SysWrite` (fds 0/1/2 are stdin/stdout/stderr). `Dir("*.HC")` globs one directory; a second true argument walks recursively. `GetChar` / `GetS` read stdin. REPL `#include` is supported.

See [`examples/include.HC`](examples/include.HC), [`examples/stdlib.HC`](examples/stdlib.HC), [`examples/files.HC`](examples/files.HC), [`examples/host.HC`](examples/host.HC).

## Nested functions

```holyc
I64 Add1(I64 x)
{
  I64 Inc()
  {
    return x + 1;
  }
  return Inc;
}
```

The nested function sees enclosing locals. Call it only while the outer frame is still on the stack.

## `#exe {}`

Compile-time HolyC on the same VM. `Print` during `#exe` is part of the program’s output. `StreamPrint` injects source that is then compiled:

```holyc
#exe {
  Print("compile-time\n");
  StreamPrint("Print(\"run-time\\n\");\n");
}
```

`StreamPrint` outside `#exe` is an error.

## Unix tools

Script arguments are **not** variadic `argc`/`argv` inside a function. They are top-level globals:

```bash
holyp tools/wc.HC -- README.md
```

```holyc
Print("%d %s\n", argc, argv[0]);
```

`argc` is the count of those args; `argv[0]` is the first user argument (not the program name). `GetS` / `GetChar` read stdin. `Exit(n)` is the process status.

First-party tools in [`tools/`](tools/): `wc.HC`, `uniq.HC`, `env.HC`, `cat.HC`. With no args, `wc` and `cat` read stdin (so they work in a pipe). Structure: `#include` prelude if needed, read `argc`/`argv` or stdin, `FileRead`/`Print`, `Exit` only if you mean to kill the process.

## Builtins (short list)

`Print`, `PutChars`, `PutS`, `ToI64`, `ToF64`, `ToBool`, `MAlloc`, `CAlloc`, `Free`, `MSize`, `StrLen`, `StrCmp`, `StrCpy`, `StrNew`, `Abs`, `Sqrt`, `Sin`, `Cos`, `Tan`, `Floor`, `Ceil`, `Round`, `Rand`, `Seed`, `Sleep`, `Exit`, `GetChar`, `GetS`.

Trigonometry is in **radians**. `Rand` with no arguments is an implicit call (zero required args). `Seed(1);` makes a run reproducible.

## CLI

```text
holyp                      # REPL — last value is `ans`
holyp <file.HC> [args...]  # compile and run (script argc/argv)
holyp <file.HC> -- a b     # `--` ends flags
holyp -e '<code>'          # eval a snippet
holyp --bytecode file.HC   # dump bytecode
holyp --ast file.HC        # dump the AST
holyp --debug file.HC      # step debugger (n/c/b/p/bt/l/q)
holyp test <dir>           # run *.HC files (`// expect:` / `// args:` / `// stdin:`)
holyp bench [file.HC ...]  # time compile+run
holyp -h | --help
holyp -V | --version
```

If `cargo install --path .` succeeded but `holyp` is “not found”, add `~/.cargo/bin` to `PATH` (distro `cargo` does not always do that), or install with `cargo install --path . --root ~/.local` so the binary lands in `~/.local/bin`.

## Not implemented

- Inline assembly, `lock {}`
- DolDoc, graphics, sound, TempleOS task/window APIs
- `#define` (HolyC itself does not have it)
- `continue` (does not exist in HolyC; use `goto`)

## Example index

| File | What it shows |
|---|---|
| [`hello.HC`](examples/hello.HC) | Print sugar and `` ` `` |
| [`fib.HC`](examples/fib.HC) | Recursion |
| [`fizzbuzz.HC`](examples/fizzbuzz.HC) | `if` / `else if` |
| [`fact.HC`](examples/fact.HC) | Recursive factorial |
| [`gcd.HC`](examples/gcd.HC) | Euclidean algorithm |
| [`collatz.HC`](examples/collatz.HC) | `while` loop |
| [`types.HC`](examples/types.HC) | Truncation, `Bool`, `F64`, literals |
| [`control.HC`](examples/control.HC) | `while` / `do` / `for` / `goto` |
| [`switch.HC`](examples/switch.HC) | Ranges, fall-through, `default` |
| [`defaults.HC`](examples/defaults.HC) | Default and skipped arguments |
| [`features.HC`](examples/features.HC) | Implicit calls, variadic `Sum`, chained cmp |
| [`bitwise.HC`](examples/bitwise.HC) | `& \| ^ <<` |
| [`math.HC`](examples/math.HC) | Power, `Sqrt` / `Sin` / `Floor` |
| [`rand.HC`](examples/rand.HC) | `Seed` / `Rand` |
| [`sort.HC`](examples/sort.HC) | Array bubble sort |
| [`strings.HC`](examples/strings.HC) | `StrLen` / `StrCmp` / `StrICmp` |
| [`class.HC`](examples/class.HC) | Fields and `lastclass` |
| [`memory.HC`](examples/memory.HC) | Pointers, heap, `union`, overlays |
| [`files.HC`](examples/files.HC) | `FileWrite` / `FileRead` / `Now` / `GetEnv` |
| [`try.HC`](examples/try.HC) | `try` / `catch` / `throw` |
| [`lang.HC`](examples/lang.HC) | Sub-switch, `&Fn`, postfix `++` |
| [`include.HC`](examples/include.HC) | `#include` another `.HC` |
| [`stdlib.HC`](examples/stdlib.HC) | Prelude: queue, hash, `StrPrint` |
| [`nested.HC`](examples/nested.HC) | Nested functions |
| [`exe.HC`](examples/exe.HC) | `#exe` + `StreamPrint` |
| [`host.HC`](examples/host.HC) | `Str2I64`, `IsDir`, `Dir` |
| [`bench.HC`](examples/bench.HC) | Tight integer loop for `holyp bench` |

`lib_add.HC` is only a helper for `include.HC`; it has no top-level prints.

---

## Türkçe

# HolyP kullanımı — HolyC eğitim yazısı

HolyP, GNU/Linux için bir **HolyC dil sanal makinesidir**. Bir `.HC` dosyasını yığın bayt koduna derleyip hemen çalıştırır. TempleOS öykünücüsü veya QEMU sarmalayıcısı değildir.

Bu dosya, HolyP’nin uyguladığı HolyC alt kümesi için bir eğitimdir. Proje özeti: [`README.md`](README.md). Uyumluluk: [`COMPAT.md`](COMPAT.md). Yol haritası: [`ROADMAP.md`](ROADMAP.md). Örnekler: [`examples/`](examples/).

```bash
holyp examples/hello.HC
# kurmadan:
cargo run --quiet -- examples/hello.HC
```

## HolyC nedir?

HolyC, Terry A. Davis’in [TempleOS](https://tinkeros.github.io/WbTempleOS/Doc/HolyC.html) dilidir. C’ye benzer; fakat kaynak dosya bir **betiktir**: zorunlu `main` yoktur. Üst düzey deyimler, dosya derlenir derlenmez yukarıdan aşağı yürür.

HolyC, C değildir. Burada işe yarayan farklar:

- `#define` yoktur; `continue` de yoktur (`goto` kullanın).
- Dize deyimi yazdırmadır: `"hello\n";` aslında `Print` çağrısıdır.
- Karakter deyimi `PutChars`’tır: `'\n';`.
- Tüm argümanlar varsayılanlıysa parantezsiz çağrı: `Greet;`.
- Üs işlemi ters tırnak: `2`10` → 1024.
- Karşılaştırmalar zincirlenebilir: `13 <= age < 20`.
- `switch` aralık kabul eder (`case 2...4:`) ve isteğe bağlı `start:` / `end:` blokları vardır.

HolyP bu dilin belgelenmiş bir alt kümesini uygular (v1.10 Veronica). Grafik, DolDoc, TempleOS çekirdeği ve satır içi assembly kapsam dışıdır.

## HolyP nedir?

```text
.HC kaynak → lexer → parser → derleyici → yığın bayt kodu → VM → stdout
```

HolyC yazarsınız, `holyp file.HC` çalıştırırsınız, yorumlayıcı stdout’a basar. Bayt kodu bir uygulama ayrıntısıdır; 1.x boyunca dondurulmaz. README’deki **kaynak** alt kümesi uyumluluk çubuğudur.

## İlk program

```holyc
"Hello from HolyC on GNU/Linux!\n";
Print("2`10 = %d\n", 2`10);
```

`hello.HC` olarak kaydedip `holyp hello.HC` çalıştırın.

- `"…";` Print şekeridir.
- `Print("fmt", args…)` açık biçimdir.
- `` ` `` üs alma operatörüdür; dize sınırlayıcısı değildir.

## Türler ve değerler

| Tür | Anlam |
|---|---|
| `U0` | void (değer yok) |
| `I8` `I16` `I32` `I64` | işaretli tamsayı |
| `U8` `U16` `U32` `U64` | işaretsiz tamsayı |
| `F64` | 64 bit kayan nokta |
| `Bool` | `TRUE` / `FALSE` (`ON` / `OFF` de geçerli) |
| `U8 *` | C dizgesi veya bayt işaretçisi (`NULL` tanımlıdır) |

Kullanımda değerler 64 bite genişler. **Atama**, bildirilen genişliğe **keser**:

```holyc
I8 tiny = 0x12345678;   // 0x78 kalır
```

Sabitler: ondalık `42`, onaltılık `0x2A`, ikili `0b1010`, kayan `3.14`, karakter `'A'`, paketlenmiş karakter `'AB'`, dize `"hi"`. TempleOS takma adları `I8i` … `U64i` aynı genişliklerdir. Üçlü işlem: `cond ? a : b`.

Örnek: [`examples/types.HC`](examples/types.HC).

## Yazdırma

| Biçim | Ne yapar |
|---|---|
| `"hello\n";` | literal `Print` |
| `"n=%d\n", n;` | biçim + argümanlar |
| `Print("n=%d\n", n);` | aynı şey, açık çağrı |
| `'\n';` | `PutChars` |

Biçim belirteçleri: `%d` / `%n` / `%i`, `%u`, `%x` / `%X`, `%c`, `%s`, `%f` / `%g` (isteğe bağlı hassasiyet), `%e`, `%p`, `%%`.

## Fonksiyonlar

```holyc
U0 Greet(U8 *name = "world")
{
  "Hello, %s!\n", name;
}

Greet;
Greet("Alihan");
```

- Önce dönüş türü, sonra ad, sonra parametreler.
- Varsayılan argüman: boş bırakılan konum varsayılanı kullanır. **Atlanan** argüman boş yuvadır: `Add(, 8)` birinci parametreye varsayılanı, ikinciye `8` verir.
- Değişken argüman: `I64 Sum(...)` ve `argc` / `argv`.
- `public` ve `extern` kabul edilir, yok sayılır.
- İleri bildirimler sonraki gövdeye bağlanır.
- İç içe fonksiyonlar dış değişkenleri okuyup yazar ([`examples/nested.HC`](examples/nested.HC)).
- Fonksiyon işaretçisi: `I64 fp = &Add; fp(2, 40);`

Örnekler: [`examples/defaults.HC`](examples/defaults.HC), [`examples/features.HC`](examples/features.HC).

## Kontrol akışı

`if` / `else`, `while`, `do`/`while`, `for`, `break`, `goto` / etiketler.

**`continue` yoktur.** Döngü gövdesinin kalanını atlamak için iterasyon sonundaki bir etikete `goto` yapın (veya `if` ile yapılandırın).

```holyc
I64 i;
for (i = 0; i < 5; i++) {
  if (i == 2)
    goto skip;
  Print("%d\n", i);
skip:
}
```

Örnek: [`examples/control.HC`](examples/control.HC).

## `switch`

```holyc
switch (k) {
  case 0: "zero\n"; break;
  case 2...4: "small\n"; break;   // kapalı aralık
  default: "other\n";
}
```

Alt-switch: `start:` girişte, `end:` çıkışta (`break` sonrası da) çalışır. Örnekler: [`examples/switch.HC`](examples/switch.HC), [`examples/lang.HC`](examples/lang.HC).

## Operatörler

Aritmetik `+ - * / %`, bit ` & | ^ ~ << >> `, mantıksal `&& || ^^`, tekli `!`, karşılaştırma, atama, `++` `--`.

Üs: `` 2`10 ``.

Zincir karşılaştırma tek ifadedir: `13 <= age < 20`, `age` 13–19 iken doğrudur.

Örnekler: [`examples/bitwise.HC`](examples/bitwise.HC), [`examples/math.HC`](examples/math.HC).

## İşaretçiler, diziler, yığın bellek

```holyc
I64 x = 7;
I64 *p = &x;
*p = 11;

I64 a[4];
I64 *q = a;
q += 2;           // adım = sizeof(I64)

U8 *s = MAlloc(32);
MemCpy(s, "HolyC", 5);
s[5] = 0;
Free(s);
```

- Yereller ve globaller çerçeve / global bayt belleğindedir.
- `MAlloc` / `CAlloc` yığın `U8*` döner; `Free` ile eşleyin. `MSize` blok boyutunu verir.
- İndeksleme ve `p += 1`, **gösterilen türün** boyutunu adım alır.
- `union` aynı baytlar üzerinde alan örtüsü. Tamsayılarda alt-int örtü: `n.u16[1] = 0x9ABC`.
- `sizeof(Type)` ve `offset(Class.member)` class/union yerleşimine göre.

Örnek: [`examples/memory.HC`](examples/memory.HC).

## `class` ve `lastclass`

```holyc
class Point {
  I64 x;
  I64 y;
  I64 Len2()
  {
    return x * x + y * y;   // çıplak `x` → `this->x`
  }
};

U0 Show(Point *p, U8 *name = lastclass)
{
  Print("%s (%d, %d)\n", name, p->x, p->y);
}

Point q;
q.x = 3;
q.y = 4;
Show(&q);                 // name = "Point"
Print("len2=%d\n", q.Len2);
```

Üye fonksiyonlar örtük `this` (`Point *`) alır. Çağrı: `obj.Method` / `obj.Method()` / `ptr->Method()`. Varsayılan argüman olarak `lastclass`, **önceki** argümanın tür adıdır. Örnek: [`examples/class.HC`](examples/class.HC).

## İstisnalar

```holyc
try {
  throw 7;
} catch {
  Print("caught except_ch=%d\n", except_ch);
}
```

`throw`, `except_ch` (ve `Fs->except_ch`) atar. `catch` gövdesi istisnayı **yutar**; yeniden fırlatmak için `catch_except = FALSE` gerekir. Bu sadeleştirilmiş bir modeldir.

Örnek: [`examples/try.HC`](examples/try.HC).

## `#include` ve prelude

```holyc
#include "lib_add.HC"
#include "Prelude.HC"
```

Arama sırası: dahil eden dosyanın dizini, sonra `HOLYP_PATH`, XDG, `~/.local/share/holyp`, `/usr/share/holyp`, `prelude/` ve **ikiliye gömülü prelude**. Tekrarlanan include’lar atlanır. `cargo install` sonrası `#include "Prelude.HC"` yeter.

`#include "Prelude.HC"` dize yardımcıları, `CQue`, büyüyen hash (`HashRem` dahil) ve dosya sarmalayıcıları getirir. `start` bir **anahtar sözcüktür**; prelude `beg` kullanır.

`#assert expr` mümkünse derleme zamanı kontrolüdür. `#help_index` / `#help_file` yok sayılır.

Konak ABI: `FileRead` / `FileWrite` / `FileExists` / `FileSize`, `Del` / `Copy` / `Move` / `RmDir`, `Now`, `GetEnv`, `StrPrint`, `Dir` / `IsDir` / `MkDir`, `SysOpen` / `SysClose` / `SysRead` / `SysWrite`. `Dir("*.HC")` glob; ikinci argüman doğruysa özyineleme. `GetChar` / `GetS` stdin okur.

Örnekler: [`examples/include.HC`](examples/include.HC), [`examples/stdlib.HC`](examples/stdlib.HC), [`examples/files.HC`](examples/files.HC), [`examples/host.HC`](examples/host.HC).

## İç içe fonksiyonlar

Dış fonksiyonun yerellerine erişir. Dış çerçeve yığındayken çağırın. Örnek: [`examples/nested.HC`](examples/nested.HC).

## `#exe {}`

Aynı VM’de derleme zamanı HolyC. `#exe` içindeki `Print` çıktıya gider. `StreamPrint` kaynak enjekte eder. `#exe` dışında `StreamPrint` hatadır. Örnek: [`examples/exe.HC`](examples/exe.HC).

## Unix araçları

Script argümanları fonksiyon içi `argc`/`argv` **değildir**; üst düzey globallerdir: `holyp tools/wc.HC -- README.md`. `argc` kullanıcı argüman sayısı; `argv[0]` ilk argüman (program adı değil).

[`tools/`](tools/): `wc.HC`, `uniq.HC`, `env.HC`, `cat.HC`.

## Yerleşikler (kısa liste)

`Print`, `PutChars`, `PutS`, `ToI64`, `ToF64`, `ToBool`, `MAlloc`, `CAlloc`, `Free`, `MSize`, `StrLen`, `StrCmp`, `StrCpy`, `StrNew`, `Abs`, `Sqrt`, `Sin`, `Cos`, `Tan`, `Floor`, `Ceil`, `Round`, `Rand`, `Seed`, `Sleep`, `Exit`, `GetChar`, `GetS`.

Trigonometri **radyan** cinsindendir. Argümansız `Rand` örtük çağrıdır. `Seed(1);` koşuyu tekrarlanabilir kılar.

## Komut satırı

```text
holyp                      # REPL — son değer `ans`
holyp <file.HC> [args...]  # derle ve çalıştır (script argc/argv)
holyp <file.HC> -- a b
holyp -e '<kod>'           # bir parçayı değerlendir
holyp --bytecode file.HC   # bayt kodu dökümü
holyp --ast file.HC        # AST dökümü
holyp --debug file.HC      # adım hata ayıklayıcı
holyp test <dizin>         # *.HC çalıştır
holyp bench [file.HC ...]  # süre ölç
holyp -h | --help
holyp -V | --version
```

`cargo install --path .` başarılı olup `holyp` bulunamıyorsa `PATH`’e `~/.cargo/bin` ekleyin (dağıtım `cargo` bunu her zaman yapmaz) veya `cargo install --path . --root ~/.local` ile `~/.local/bin` altına kurun.

## Henüz yok

- Satır içi assembly, `lock {}`
- DolDoc, grafik, ses, TempleOS görev/pencere API’leri
- `#define` (HolyC’de zaten yoktur)
- `continue` (HolyC’de yoktur; `goto` kullanın)

## Örnek dizini

İngilizce bölümdeki tabloyla aynı dosyalar: merhaba / Fibonacci / FizzBuzz / faktöriyel / EBOB / Collatz; türler ve kontrol; `switch` / varsayılan argüman / bit / matematik / rastgele; dizi sıralama; dizgeler; `class`; bellek; dosya; `try`; `#include`; prelude; `holyp bench` döngüsü.
