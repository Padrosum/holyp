mod ast;
mod compiler;
mod debug;
mod dump;
mod error;
mod include;
mod layout;
mod lexer;
mod memory;
mod parser;
mod repl;
mod runtime;
mod testrun;
mod token;
mod value;
mod vm;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub use compiler::Compiled;
pub use error::{Error, Result};
pub use repl::ReplSession;
pub use value::{Function, Value};
pub use vm::Vm;

use compiler::Compiler;
use lexer::Lexer;
use parser::Parser;
use token::{Token, TokenKind};

pub fn parse_source(src: &str, file: &str) -> Result<ast::Program> {
    parse_source_with(src, file, Vec::new())
}

pub(crate) fn parse_source_with(src: &str, file: &str, types: Vec<String>) -> Result<ast::Program> {
    let tokens = Lexer::new(src, file)
        .tokenize()
        .map_err(|e| e.with_source(src))?;
    let mut seen = HashSet::new();
    let parent = Path::new(file).parent().unwrap_or_else(|| Path::new("."));
    let mut tokens = splice_includes(tokens, parent, &mut seen).map_err(|e| e.with_source(src))?;
    finish_tokens(&mut tokens, file);
    Parser::new(tokens)
        .with_types(types)
        .parse()
        .map_err(|e| e.with_source(src))
}

pub fn load_program(path: &Path) -> Result<ast::Program> {
    let mut seen = HashSet::new();
    let mut tokens = load_tokens(path, &mut seen)?;
    finish_tokens(&mut tokens, &path.to_string_lossy());
    Parser::new(tokens).parse()
}

fn finish_tokens(tokens: &mut Vec<Token>, file: &str) {
    tokens.retain(|t| !matches!(t.kind, TokenKind::Eof));
    let span = tokens
        .last()
        .map(|t| t.span.clone())
        .unwrap_or_else(|| error::Span::new(file, 1, 1));
    tokens.push(Token::new(TokenKind::Eof, span));
}

fn load_tokens(path: &Path, seen: &mut HashSet<PathBuf>) -> Result<Vec<Token>> {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !seen.insert(canon) {
        return Ok(Vec::new());
    }
    let src = fs::read_to_string(path)?;
    let file = path.to_string_lossy().to_string();
    let tokens = Lexer::new(&src, &file)
        .tokenize()
        .map_err(|e| e.with_source(&src))?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    splice_includes(tokens, parent, seen)
}

fn load_include(src: include::IncludeSrc, seen: &mut HashSet<PathBuf>) -> Result<Vec<Token>> {
    match src {
        include::IncludeSrc::Path(p) => load_tokens(&p, seen),
        include::IncludeSrc::Embedded { name, src } => {
            let key = PathBuf::from(format!("<embedded:{name}>"));
            if !seen.insert(key) {
                return Ok(Vec::new());
            }
            let file = format!("<prelude/{name}>");
            let tokens = Lexer::new(src, &file)
                .tokenize()
                .map_err(|e| e.with_source(src))?;
            splice_includes(tokens, Path::new("<prelude>"), seen)
        }
    }
}

fn splice_includes(
    tokens: Vec<Token>,
    from_dir: &Path,
    seen: &mut HashSet<PathBuf>,
) -> Result<Vec<Token>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if matches!(tokens[i].kind, TokenKind::Include) {
            let span = tokens[i].span.clone();
            i += 1;
            let inc = match tokens.get(i) {
                Some(t) => match &t.kind {
                    TokenKind::String(s) => {
                        i += 1;
                        s.clone()
                    }
                    _ => {
                        return Err(Error::at(span, "#include expects a string path"));
                    }
                },
                None => return Err(Error::at(span, "#include expects a string path")),
            };
            if matches!(tokens.get(i).map(|t| &t.kind), Some(TokenKind::Semicolon)) {
                i += 1;
            }
            let Some(src) = include::resolve_include(from_dir, &inc) else {
                return Err(Error::at(span, format!("cannot #include \"{inc}\"")));
            };
            out.extend(load_include(src, seen)?);
            continue;
        }
        if !matches!(tokens[i].kind, TokenKind::Eof) {
            out.push(tokens[i].clone());
        }
        i += 1;
    }
    Ok(out)
}

pub fn compile_program(program: &ast::Program) -> Result<Compiled> {
    let (expanded, exe_stdout) = expand_exe(program)?;
    let mut compiled = Compiler::compile(&expanded)?;
    compiled.exe_stdout = exe_stdout;
    Ok(compiled)
}

fn expand_exe(program: &ast::Program) -> Result<(ast::Program, String)> {
    let mut items = Vec::new();
    let mut exe_out = String::new();
    for item in &program.items {
        match item {
            ast::Item::Exe {
                items: inner,
                span: _,
            } => {
                let inner_prog = ast::Program {
                    items: inner.clone(),
                };
                let (inner_exp, inner_out) = expand_exe(&inner_prog)?;
                exe_out.push_str(&inner_out);
                let compiled = Compiler::compile(&inner_exp)?;
                let mut vm = Vm::new_capture();
                vm.exe_mode = true;
                vm.load_compiled(&compiled);
                let _ = vm.set_script_args(&[]);
                vm.run_function(Rc::clone(&compiled.script))?;
                exe_out.push_str(&vm.captured);
                if !vm.stream_buf.is_empty() {
                    let injected = parse_source(&vm.stream_buf, "<#exe>")?;
                    let (inj, inj_out) = expand_exe(&injected)?;
                    exe_out.push_str(&inj_out);
                    items.extend(inj.items);
                }
            }
            other => items.push(other.clone()),
        }
    }
    Ok((ast::Program { items }, exe_out))
}

pub fn compile_source(src: &str, file: &str) -> Result<Compiled> {
    let program = parse_source(src, file)?;
    compile_program(&program).map_err(|e| e.with_source(src))
}

pub fn exec_source(src: &str, file: &str) -> Result<String> {
    exec_source_opts(src, file, &[], None)
}

pub fn exec_source_opts(
    src: &str,
    file: &str,
    args: &[String],
    stdin: Option<&[u8]>,
) -> Result<String> {
    let compiled = compile_source(src, file)?;
    let mut vm = Vm::new_capture();
    if let Some(data) = stdin {
        vm.set_stdin_bytes(data);
    }
    vm.load_compiled(&compiled);
    vm.set_script_args(args)?;
    vm.run_function(Rc::clone(&compiled.script))?;
    Ok(format!("{}{}", compiled.exe_stdout, vm.captured))
}

pub fn exec_file(path: &Path) -> Result<String> {
    exec_file_opts(path, &[], None)
}

pub fn exec_file_opts(path: &Path, args: &[String], stdin: Option<&[u8]>) -> Result<String> {
    let program = load_program(path)?;
    let compiled = compile_program(&program)?;
    let mut vm = Vm::new_capture();
    if let Some(data) = stdin {
        vm.set_stdin_bytes(data);
    }
    vm.load_compiled(&compiled);
    vm.set_script_args(args)?;
    vm.run_function(Rc::clone(&compiled.script))?;
    Ok(format!("{}{}", compiled.exe_stdout, vm.captured))
}

pub fn run_file_stdout(path: &Path) -> Result<Value> {
    run_file_stdout_opts(path, &[])
}

pub fn run_file_stdout_opts(path: &Path, args: &[String]) -> Result<Value> {
    let program = load_program(path)?;
    let compiled = compile_program(&program)?;
    if !compiled.exe_stdout.is_empty() {
        print!("{}", compiled.exe_stdout);
    }
    let mut vm = Vm::new_stdout();
    vm.load_compiled(&compiled);
    vm.set_script_args(args)?;
    vm.run_function(Rc::clone(&compiled.script))
}

pub fn dump_file(path: &Path) -> Result<String> {
    let program = load_program(path)?;
    let compiled = compile_program(&program)?;
    Ok(dump::disassemble_all(&compiled))
}

pub fn dump_source(src: &str, file: &str) -> Result<String> {
    let compiled = compile_source(src, file)?;
    Ok(dump::disassemble_all(&compiled))
}

pub fn dump_ast_source(src: &str, file: &str) -> Result<String> {
    let program = parse_source(src, file)?;
    Ok(dump::dump_program(&program))
}

pub fn dump_ast_file(path: &Path) -> Result<String> {
    let program = load_program(path)?;
    Ok(dump::dump_program(&program))
}

pub fn run_repl() -> Result<()> {
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    let mut stdout = std::io::stdout();
    repl::run_repl(&mut lock, &mut stdout)
}

pub fn debug_file(path: &Path) -> Result<()> {
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    let mut stdout = std::io::stdout();
    debug::debug_file(path, &mut lock, &mut stdout)
}

pub fn run_tests(dir: &Path) -> Result<u8> {
    let mut stdout = std::io::stdout();
    let report = testrun::run_tests(dir, &mut stdout)?;
    if report.failed == 0 { Ok(0) } else { Ok(1) }
}

pub fn bench_file(path: &Path, iters: u32) -> Result<(std::time::Duration, std::time::Duration)> {
    use std::time::Instant;
    let t0 = Instant::now();
    let program = load_program(path)?;
    let compiled = compile_program(&program)?;
    let compile_dt = t0.elapsed();
    let n = iters.max(1);
    let t1 = Instant::now();
    for _ in 0..n {
        let mut vm = Vm::new_capture();
        vm.load_compiled(&compiled);
        vm.run_function(Rc::clone(&compiled.script))?;
    }
    Ok((compile_dt, t1.elapsed()))
}

pub fn run_bench(files: &[String], iters: u32) -> Result<u8> {
    let defaults = [
        "examples/fib.HC",
        "examples/fizzbuzz.HC",
        "examples/bench.HC",
    ];
    let paths: Vec<PathBuf> = if files.is_empty() {
        defaults
            .iter()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .collect()
    } else {
        files.iter().map(PathBuf::from).collect()
    };
    if paths.is_empty() {
        return Err(Error::msg(
            "holyp bench: no files (pass paths or run from the repo root)",
        ));
    }
    let iters = iters.max(1);
    println!(
        "{:<28} {:>10} {:>12} {:>10}",
        "file",
        "compile",
        format!("run x{iters}"),
        "/iter"
    );
    for path in &paths {
        let (compile_dt, run_dt) = bench_file(path, iters)?;
        let per = run_dt / iters;
        println!(
            "{:<28} {:>10?} {:>12?} {:>10?}",
            path.display(),
            compile_dt,
            run_dt,
            per
        );
    }
    println!("dispatch: Rust match on Copy Op (LLVM jump table); no JIT");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> String {
        exec_source(src, "test.HC").unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn hello() {
        assert_eq!(run(r#""Hello, World!\n";"#), "Hello, World!\n");
    }

    #[test]
    fn print_int() {
        assert_eq!(run(r#"Print("%d\n", 40 + 2);"#), "42\n");
    }

    #[test]
    fn fib() {
        let src = r#"
I64 Fib(I64 n) {
  if (n <= 1) return n;
  return Fib(n - 1) + Fib(n - 2);
}
Print("%d\n", Fib(10));
"#;
        assert_eq!(run(src), "55\n");
    }

    #[test]
    fn chained_cmp() {
        let src = r#"
I64 age = 16;
if (13 <= age < 20)
  "teen\n";
else
  "no\n";
"#;
        assert_eq!(run(src), "teen\n");
    }

    #[test]
    fn for_loop() {
        let src = r#"
I64 s = 0;
I64 i;
for (i = 1; i <= 10; i++)
  s += i;
Print("%d\n", s);
"#;
        assert_eq!(run(src), "55\n");
    }

    #[test]
    fn power() {
        assert_eq!(run(r#"Print("%d\n", 2`10);"#), "1024\n");
    }

    #[test]
    fn default_args() {
        let src = r#"
I64 Add(I64 a = 1, I64 b) {
  return a + b;
}
Print("%d\n", Add(, 4));
"#;
        assert_eq!(run(src), "5\n");
    }

    #[test]
    fn switch_case() {
        let src = r#"
I64 i;
for (i = 0; i < 3; i++)
  switch (i) {
    case: Print("%d ", i); break;
    case: Print("%d ", i); break;
    case: Print("%d", i); break;
  }
"\n";
"#;
        assert_eq!(run(src), "0 1 2\n");
    }

    #[test]
    fn array() {
        let src = r#"
I64 a[3];
a[0] = 7;
a[1] = 8;
a[2] = a[0] + a[1];
Print("%d\n", a[2]);
"#;
        assert_eq!(run(src), "15\n");
    }

    #[test]
    fn class_point() {
        let src = r#"
class Point {
  I64 x;
  I64 y;
};

Point p;
p.x = 3;
p.y = 4;
Print("%d\n", p.x * p.x + p.y * p.y);
"#;
        assert_eq!(run(src), "25\n");
    }

    #[test]
    fn implicit_call() {
        let src = r#"
U0 Hi() {
  "hi\n";
}
Hi;
"#;
        assert_eq!(run(src), "hi\n");
    }

    #[test]
    fn trunc_i8() {
        let src = r#"
I8 x;
x = 0x12345678;
Print("%X\n", x);
"#;
        assert_eq!(run(src), "78\n");
    }

    #[test]
    fn case_range_and_goto() {
        let src = r#"
I64 n = 6;
switch (n) {
  case 4...7: "in-range\n"; goto done;
  default: "out\n";
}
done:
"#;
        assert_eq!(run(src), "in-range\n");
    }

    #[test]
    fn while_and_bool() {
        let src = r#"
I64 i = 0;
while (i < 3) {
  Print("%d", i);
  i++;
}
"\n";
"#;
        assert_eq!(run(src), "012\n");
    }

    #[test]
    fn pointers_and_deref() {
        let src = r#"
I64 x = 7;
I64 *p = &x;
*p = 9;
Print("%d %d\n", x, *p);
"#;
        assert_eq!(run(src), "9 9\n");
    }

    #[test]
    fn pointer_arrays_keep_their_type() {
        let src = r#"
class P { I64 x; U8 *name; };
U8 *g[2];
g[0] = "elma"; g[1] = "armut";
"%s %s %d %c\n", g[0], g[1], StrCmp(g[0], "elma"), g[1][2];
U0 F() {
  U8 *a[3]; a[0] = "bir"; a[1] = "iki"; a[2] = 0;
  U8 **q = &a[0];
  "%s %s\n", q[1], *(&a[0] + 1);
  q++; *q = "uc";
  "%s\n", a[1];
  if (!a[2]) "null\n";
  a[0]++; "%s %s\n", a[0], ++a[1];
  P n; n.x = 3; n.name = "n";
  P *d[1]; d[0] = &n;
  "%d %s\n", d[0]->x, d[0]->name;
  I64 k = 5; I64 *kp = &k; I64 **kpp = &kp;
  **kpp = 9;
  "%d\n", k;
}
F;
U8 **h = MAlloc(16);
h[0] = "e0"; h[1] = "e1";
"%s %s\n", h[0], h[1];
"#;
        assert_eq!(
            run(src),
            "elma armut 0 m\niki iki\nuc\nnull\nir c\n3 n\n9\ne0 e1\n"
        );
    }

    #[test]
    fn pointer_arith_array() {
        let src = r#"
I64 a[3];
a[0] = 1;
a[1] = 2;
a[2] = 3;
I64 *p = a;
Print("%d\n", p[1]);
p += 1;
Print("%d\n", *p);
"#;
        assert_eq!(run(src), "2\n2\n");
    }

    #[test]
    fn heap_memset_msize() {
        let src = r#"
U8 *s = MAlloc(16);
MemSet(s, 'A', 3);
s[3] = 0;
Print("%s\n", s);
Print("%d\n", MSize(s));
Free(s);
"#;
        assert_eq!(run(src), "AAA\n16\n");
    }

    #[test]
    fn union_overlay() {
        let src = r#"
union Pack {
  I64 i;
  U8 u8[8];
};
Pack p;
p.i = 0x12345678;
Print("%X\n", p.u8[0]);
"#;
        assert_eq!(run(src), "78\n");
    }

    #[test]
    fn subint_access() {
        let src = r#"
I64 i = 0x123456780000DEF0;
i.u16[1] = 0x9ABC;
Print("%X\n", i.u16[1]);
"#;
        assert_eq!(run(src), "9ABC\n");
    }

    #[test]
    fn sizeof_offset() {
        let src = r#"
class Point {
  I64 x;
  I64 y;
};
Print("%d %d\n", sizeof(Point), offset(Point.y));
"#;
        assert_eq!(run(src), "16 8\n");
    }

    #[test]
    fn try_catch_throw() {
        let src = r#"
try {
  throw 7;
  "no\n";
} catch {
  Print("%d\n", except_ch);
}
"#;
        assert_eq!(run(src), "7\n");
    }

    #[test]
    fn nested_try_rethrow() {
        let src = r#"
try {
  try {
    throw 1;
  } catch {
    catch_except = FALSE;
  }
} catch {
  "outer\n";
}
"#;
        assert_eq!(run(src), "outer\n");
    }

    #[test]
    fn subswitch_break_runs_epilogue() {
        let src = r#"
I64 i;
for (i = 0; i < 2; i++)
  switch (i) {
  start:
    "go ";
    case 0: "zero "; break;
    case 1: "one ";
  end:
    "end\n";
  }
"#;
        assert_eq!(run(src), "go zero end\ngo one end\n");
    }

    #[test]
    fn postfix_index() {
        let src = r#"
I64 a[2];
a[0] = 5;
Print("%d %d\n", a[0]++, a[0]);
"#;
        assert_eq!(run(src), "5 6\n");
    }

    #[test]
    fn function_pointer() {
        let src = r#"
I64 Add(I64 a, I64 b) {
  return a + b;
}
I64 fp = &Add;
Print("%d\n", fp(20, 22));
"#;
        assert_eq!(run(src), "42\n");
    }

    #[test]
    fn lastclass_default() {
        let src = r#"
class Point {
  I64 x;
};
U0 Show(Point *p, U8 *name = lastclass) {
  Print("%s\n", name);
}
Point q;
Show(&q);
"#;
        assert_eq!(run(src), "Point\n");
    }

    #[test]
    fn forward_decl_binds() {
        let src = r#"
I64 Inc(I64 n);
I64 Inc(I64 n) {
  return n + 1;
}
Print("%d\n", Inc(41));
"#;
        assert_eq!(run(src), "42\n");
    }

    #[test]
    fn nested_function_reads_parent() {
        let src = r#"
I64 Add1(I64 x)
{
  I64 Inc()
  {
    return x + 1;
  }
  return Inc;
}
Print("%d\n", Add1(41));
"#;
        assert_eq!(run(src), "42\n");
    }

    #[test]
    fn exe_print_and_stream() {
        let src = r#"
#exe {
  Print("from-exe\n");
  StreamPrint("Print(\"from-stream\\n\");\n");
}
"#;
        assert_eq!(run(src), "from-exe\nfrom-stream\n");
    }

    #[test]
    fn script_argc_argv() {
        let src = r#"
Print("%d %s\n", argc, argv[0]);
"#;
        let out = exec_source_opts(src, "t.HC", &["hello".into()], None).unwrap();
        assert_eq!(out, "1 hello\n");
    }

    #[test]
    fn gets_stdin() {
        let src = r#"
U8 *s = GetS;
Print("%s\n", s);
"#;
        let out = exec_source_opts(src, "t.HC", &[], Some(b"abc\n")).unwrap();
        assert_eq!(out, "abc\n");
    }

    #[test]
    fn error_shows_snippet() {
        let err = match compile_source("I64 x = ;\n", "snip.HC") {
            Ok(_) => panic!("expected compile error"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains("I64 x = ;"), "{err}");
        assert!(err.contains("^"), "{err}");
    }

    #[test]
    fn ast_dump_contains_fn() {
        let dump = dump_ast_source("I64 Add(I64 a, I64 b) { return a + b; }\n", "t.HC").unwrap();
        assert!(dump.contains("fn Add"), "{dump}");
        assert!(dump.contains("return"), "{dump}");
    }

    #[test]
    fn bytecode_has_stack_depth() {
        let dump = dump_source("Print(\"%d\\n\", 1+2);\n", "t.HC").unwrap();
        assert!(dump.contains("depth"), "{dump}");
        assert!(dump.contains("Add"), "{dump}");
    }

    #[test]
    fn repl_ans_and_function() {
        let mut r = ReplSession::new_capture();
        let e = r.eval("I64 Add(I64 a, I64 b) { return a + b; }").unwrap();
        assert!(e.ans.is_empty());
        let e = r.eval("Add(20, 22)").unwrap();
        assert_eq!(e.ans, "42");
        let e = r.eval("ans + 1").unwrap();
        assert_eq!(e.ans, "43");
    }

    #[test]
    fn hc_test_runner() {
        let mut buf = Vec::new();
        let report = testrun::run_tests(std::path::Path::new("tests/fixtures"), &mut buf)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(report.failed, 0, "{}", String::from_utf8_lossy(&buf));
        assert!(report.passed >= 2);
    }

    #[test]
    fn debug_steps_instructions() {
        let spans = debug::debug_source_scripted(
            "I64 x = 1 + 2;\n",
            "t.HC",
            &[
                debug::DebugAction::Step,
                debug::DebugAction::Continue,
                debug::DebugAction::Quit,
            ],
        )
        .unwrap();
        assert!(!spans.is_empty());
        assert_eq!(spans[0].file, "t.HC");
    }

    #[test]
    fn prelude_list_hash_strprint() {
        let out =
            exec_file(std::path::Path::new("examples/stdlib.HC")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(out, "que 2\ntwo=2 miss=-1\nicmp 0\nhi 7\n");
    }

    #[test]
    fn host_file_now_env() {
        let p = std::env::temp_dir().join("holyp_host_test.txt");
        let path = p.to_string_lossy().replace('\\', "/");
        let src = format!(
            r#"
FileWrite("{path}", "xy", 2);
U8 *s = FileRead("{path}");
Print("%d %s\n", FileExists("{path}"), s);
Print("%d\n", Now() > 0);
U8 *home = GetEnv("PATH");
Print("%d\n", StrLen(home) > 0);
"#
        );
        let out = run(&src);
        assert!(out.starts_with("1 xy\n1\n1\n"), "{out}");
    }

    #[test]
    fn bench_hello_runs() {
        bench_file(std::path::Path::new("tests/fixtures/hello.HC"), 1)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    #[test]
    fn compat_suite() {
        let mut buf = Vec::new();
        let report = testrun::run_tests(std::path::Path::new("compat"), &mut buf)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(report.failed, 0, "{}", String::from_utf8_lossy(&buf));
        assert!(report.passed >= 5);
    }

    #[test]
    fn ptr_eq_is_by_address() {
        let src = r#"
I64 x = 1;
I64 *p = &x;
U8 *q = &x;
Print("%d\n", p == q);
"#;
        assert_eq!(run(src), "1\n");
    }

    #[test]
    fn ternary_expr() {
        assert_eq!(run(r#"Print("%d\n", 1 ? 7 : 9);"#), "7\n");
        assert_eq!(run(r#"Print("%d\n", 0 ? 7 : 9);"#), "9\n");
    }

    #[test]
    fn int_aliases() {
        assert_eq!(run("I32i n = 4;\nPrint(\"%d\\n\", n);\n"), "4\n");
    }

    #[test]
    fn class_method_this() {
        let src = r#"
class Point {
  I64 x;
  I64 y;
  I64 Len2() {
    return x * x + y * y;
  }
};
Point p;
p.x = 3;
p.y = 4;
Print("%d\n", p.Len2());
"#;
        assert_eq!(run(src), "25\n");
    }

    #[test]
    fn compile_time_assert() {
        assert_eq!(run("#assert 2==2;\n\"ok\\n\";\n"), "ok\n");
        assert!(compile_source("#assert 1==0;\n", "t.HC").is_err());
    }

    #[test]
    fn prelude_is_embedded() {
        assert!(crate::include::embedded("Prelude.HC").is_some());
        assert!(crate::include::embedded("Hash.HC").is_some());
        let out = exec_source(
            "#include \"Prelude.HC\"\nPrint(\"%d\\n\", Str2I64(\"42\"));\n",
            "<eval>",
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(out, "42\n");
    }

    #[test]
    fn string_literal_loop_constant_memory() {
        let src = r#"
U8 *Tag() { return "tag"; }
I64 Sum(...) {
  I64 j, t = 0;
  for (j = 0; j < argc; j++)
    t += argv[j];
  return t;
}
I64 Tick(I64 n) {
  U8 *buf = MAlloc(32);
  I64 i, acc = 0;
  for (i = 0; i < n; i++) {
    U8 *p = "alpha";
    acc += p[0] + "beta"[1];
    acc += StrLen("gamma") + StrCmp("delta", "delta");
    StrCpy(buf, "epsilon");
    MemCpy(buf, "zeta", 5);
    acc += StrLen(Tag()) + Sum(1, 2, 3);
    if (i == 0)
      Print("%s", "once");
  }
  Free(buf);
  return acc;
}
"#;
        let run_loop = |iters: i64| -> (usize, usize, usize, String) {
            let prog = format!("{src}\nPrint(\"%d\", Tick({iters}));\n");
            let c = compile_source(&prog, "direct.HC").unwrap();
            let mut v = Vm::new_capture();
            v.load_compiled(&c);
            v.run_function(Rc::clone(&c.script)).unwrap();
            (
                v.heap_live_blocks(),
                v.heap_live_bytes(),
                v.heap_total_slots(),
                v.captured,
            )
        };
        let (b1, bytes1, slots1, _) = run_loop(100);
        let (b2, bytes2, slots2, _) = run_loop(20_000);
        assert_eq!(b1, b2, "live blocks grew across loop iterations");
        assert_eq!(bytes1, bytes2, "live bytes grew across loop iterations");
        assert_eq!(slots1, slots2, "heap slots grew across loop iterations");
        assert!(b2 <= 16, "unexpectedly many literal blocks: {b2}");

        // Direct check with repeated Print and print-sugar in a loop.
        let print_loop = |iters: i64| -> (usize, usize, usize) {
            let prog = format!(
                r#"
I64 i;
for (i = 0; i < {iters}; i++) {{
  Print("%s", "hi");
  "ok";
}}
"#
            );
            let c = compile_source(&prog, "print.HC").unwrap();
            let mut v = Vm::new_capture();
            v.load_compiled(&c);
            v.run_function(Rc::clone(&c.script)).unwrap();
            (
                v.heap_live_blocks(),
                v.heap_live_bytes(),
                v.heap_total_slots(),
            )
        };
        assert_eq!(print_loop(50), print_loop(10_000));

        // In a REPL session, loop memory within an eval is independent of iteration count.
        let mut r = ReplSession::new_capture();
        r.eval(src).unwrap();
        let b0 = r.vm().heap_live_blocks();
        r.eval("Tick(100)").unwrap();
        let d1 = r.vm().heap_live_blocks() - b0;
        let b1 = r.vm().heap_live_blocks();
        r.eval("Tick(20000)").unwrap();
        let d2 = r.vm().heap_live_blocks() - b1;
        assert_eq!(d1, d2);
        assert!(d2 <= 16, "unexpectedly many literal blocks in REPL: {d2}");
    }

    #[test]
    fn alloc_free_and_free_literal_loop_constant_memory() {
        let run_loop = |iters: i64| -> (usize, usize, usize) {
            let src = format!(
                r#"
I64 i;
for (i = 0; i < {iters}; i++) {{
  U8 *s = StrPrint("n=%d", i);
  Free(s);
  U8 *m = MAlloc(32);
  Free(m);
  U8 *l = "ephemeral";
  Free(l);
}}
"#
            );
            let compiled = compile_source(&src, "free_loop.HC").unwrap();
            let mut vm = Vm::new_capture();
            vm.load_compiled(&compiled);
            vm.run_function(Rc::clone(&compiled.script)).unwrap();
            (
                vm.heap_live_blocks(),
                vm.heap_live_bytes(),
                vm.heap_total_slots(),
            )
        };
        let s1 = run_loop(1_000);
        let s2 = run_loop(20_000);
        assert_eq!(s1, s2, "heap grew across alloc/free loop");
        assert_eq!(s2.0, 1); // only the format string literal "%d" stays live
    }

    #[test]
    fn free_literal_and_use_after_free() {
        let src = r#"
U8 *p = "hello";
p[0] = 'H';
Print("%s ", "hello");
Free(p);
Print("%s\n", "hello");
"#;
        assert_eq!(run(src), "Hello hello\n");

        // Dereferencing the freed literal pointer must fail even after re-evaluating the literal.
        let uaf = r#"
U8 *p = "hello";
Free(p);
U8 *q = "hello";
Print("%d %s\n", *p, q);
"#;
        let err = exec_source(uaf, "uaf.HC").unwrap_err().to_string();
        assert!(err.contains("use after free"), "{err}");
    }

    #[test]
    fn repl_literal_isolation_and_free() {
        let mut r = ReplSession::new_capture();
        r.eval(r#"U8 *a = "alpha";"#).unwrap();
        r.eval(r#"U8 *b = "beta";"#).unwrap();
        let out = r.eval(r#"Print("%s %s\n", a, b);"#).unwrap();
        assert_eq!(out.stdout, "alpha beta\n");

        // Freeing a literal in one chunk makes the freed pointer unreachable
        // without breaking later evaluations of the same literal.
        r.eval("Free(a);").unwrap();
        let err = match r.eval("*a") {
            Ok(_) => panic!("expected use after free"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains("use after free"), "{err}");
        let out = r.eval(r#"Print("%s\n", "alpha");"#).unwrap();
        assert_eq!(out.stdout, "alpha\n");

        // Repeated literal-free evaluations must not leak empty argv blocks.
        r.eval("1 + 1").unwrap();
        let before = (
            r.vm().heap_live_blocks(),
            r.vm().heap_live_bytes(),
            r.vm().heap_total_slots(),
        );
        for _ in 0..200 {
            let e = r.eval("1 + 1").unwrap();
            assert_eq!(e.ans, "2");
        }
        let after = (
            r.vm().heap_live_blocks(),
            r.vm().heap_live_bytes(),
            r.vm().heap_total_slots(),
        );
        assert_eq!(before, after);
    }

    #[test]
    fn compiled_reused_across_vms_isolates_literals() {
        let src = r#"
U8 *p = "abc";
Print("%s ", p);
p[0] = 'X';
Print("%s\n", "abc");
"#;
        let compiled = compile_source(src, "reuse.HC").unwrap();
        for _ in 0..3 {
            let mut vm = Vm::new_capture();
            vm.load_compiled(&compiled);
            vm.run_function(Rc::clone(&compiled.script)).unwrap();
            assert_eq!(vm.captured, "abc Xbc\n");
        }
    }
}
