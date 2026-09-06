use holyp::{
    Error, compile_source, debug_file, dump_ast_file, dump_ast_source, dump_file, dump_source,
    run_bench, run_repl, run_tests,
};
use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;

fn usage() -> String {
    r#"HolyP — HolyC bytecode VM for GNU/Linux

Usage:
  holyp                      interactive REPL (ans is the last value)
  holyp <file.HC> [args ...]
  holyp <file.HC> -- <args ...>  script argc/argv after --
  holyp -e '<code>'          eval a snippet
  holyp --bytecode <file>    dump bytecode (stack-effect comments)
  holyp --ast <file>         dump the AST
  holyp --debug <file>       step debugger
  holyp test <dir>           run *.HC files in a directory
  holyp bench [file.HC ...]  time compile+run (default: examples)
  holyp -h | --help
  holyp -V | --version

A HolyC source file is compiled and run on a stack VM.
Top-level statements execute in order (no Main required).

Debugger:  n step  c continue  b [file:]line  p name  bt  l  q
Test files: optional first-line `// expect: ...` or `// error: ...`,
            or a sibling `.HC.out` golden file.
"#
    .to_string()
}

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

fn real_main() -> Result<u8, Error> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        run_repl()?;
        return Ok(0);
    }

    let mut eval = None;
    let mut bytecode = false;
    let mut ast = false;
    let mut debug = false;
    let mut test_dir: Option<String> = None;
    let mut file: Option<String> = None;
    let mut script_args: Vec<String> = Vec::new();
    let mut end_opts = false;
    let mut i = 0;
    while i < args.len() {
        let s = args[i].as_str();
        if end_opts {
            if file.is_none() {
                file = Some(s.to_string());
            } else {
                script_args.push(s.to_string());
            }
            i += 1;
            continue;
        }
        match s {
            "-h" | "--help" => {
                print!("{}", usage());
                return Ok(0);
            }
            "-V" | "--version" => {
                println!("holyp {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
            "-e" | "--eval" => {
                i += 1;
                eval = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| Error::msg("-e requires code"))?,
                );
            }
            "-b" | "--bytecode" => bytecode = true,
            "--ast" => ast = true,
            "-d" | "--debug" => debug = true,
            "test" => {
                i += 1;
                test_dir = Some(
                    args.get(i)
                        .cloned()
                        .ok_or_else(|| Error::msg("holyp test requires a directory"))?,
                );
            }
            "bench" => {
                let rest: Vec<String> = args[i + 1..].to_vec();
                return run_bench(&rest, 20);
            }
            "-i" | "--repl" => {
                run_repl()?;
                return Ok(0);
            }
            "--" => end_opts = true,
            s if s.starts_with('-') => {
                return Err(Error::msg(format!("unknown option {s}")));
            }
            s => {
                if file.is_none() {
                    file = Some(s.to_string());
                } else {
                    script_args.push(s.to_string());
                }
            }
        }
        i += 1;
    }

    if let Some(dir) = test_dir {
        return run_tests(Path::new(&dir));
    }

    if let Some(code) = eval {
        if ast {
            print!("{}", dump_ast_source(&code, "<eval>")?);
            return Ok(0);
        }
        if bytecode {
            print!("{}", dump_source(&code, "<eval>")?);
            return Ok(0);
        }
        let compiled = compile_source(&code, "<eval>")?;
        let mut vm = holyp::Vm::new_stdout();
        vm.load_compiled(&compiled);
        if !compiled.exe_stdout.is_empty() {
            print!("{}", compiled.exe_stdout);
        }
        vm.set_script_args(&script_args)?;
        vm.run_function(Rc::clone(&compiled.script))?;
        return Ok(0);
    }

    let Some(file) = file else {
        run_repl()?;
        return Ok(0);
    };
    let path = Path::new(&file);
    if !path.exists() {
        return Err(Error::msg(format!("file not found: {file}")));
    }
    if ast {
        print!("{}", dump_ast_file(path)?);
        return Ok(0);
    }
    if bytecode {
        print!("{}", dump_file(path)?);
        return Ok(0);
    }
    if debug {
        debug_file(path)?;
        return Ok(0);
    }
    holyp::run_file_stdout_opts(path, &script_args)?;
    Ok(0)
}
