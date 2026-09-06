use crate::error::{Result, Span, line_at};
use crate::vm::Vm;
use crate::{compile_program, load_program};
use std::collections::HashSet;
use std::fs;
use std::io::{BufRead, Write};
use std::path::Path;
use std::rc::Rc;

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugAction {
    Step,
    Continue,
    Quit,
}

pub fn debug_file(path: &Path, input: &mut impl BufRead, out: &mut impl Write) -> Result<()> {
    let src = fs::read_to_string(path)?;
    let file = path.to_string_lossy().to_string();
    let program = load_program(path)?;
    let compiled = compile_program(&program)?;
    let mut vm = Vm::new_stdout();
    vm.load_compiled(&compiled);
    let _ = vm.set_script_args(&[]);
    debug_run(
        &mut vm,
        Rc::clone(&compiled.script),
        &src,
        &file,
        input,
        out,
    )
}

pub fn debug_run(
    vm: &mut Vm,
    func: Rc<crate::value::Function>,
    src: &str,
    file: &str,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<()> {
    vm.prepare_function(func);
    let mut breakpoints: HashSet<(String, u32)> = HashSet::new();
    let mut stepping = true;
    writeln!(
        out,
        "debug  n step  c continue  b [file:]line  p name  bt  l  q"
    )
    .ok();
    while let Some(span) = vm.peek_span() {
        let hit = stepping || breakpoints.contains(&(span.file.clone(), span.line));
        if hit {
            show_loc(out, &span, src, file);
            loop {
                write!(out, "(dbg) ").ok();
                out.flush().ok();
                let mut line = String::new();
                if input.read_line(&mut line)? == 0 {
                    return Ok(());
                }
                let cmd = line.trim();
                if cmd.is_empty() || cmd == "n" || cmd == "s" {
                    stepping = true;
                    break;
                }
                if cmd == "c" {
                    stepping = false;
                    break;
                }
                if cmd == "q" || cmd == "quit" {
                    return Ok(());
                }
                if cmd == "bt" {
                    for (i, (name, sp, ip)) in vm.call_stack().iter().enumerate() {
                        writeln!(out, "#{i} {name}  {sp}  ip={ip}").ok();
                    }
                    continue;
                }
                if cmd == "l" || cmd == "locals" {
                    for (n, v) in vm.current_locals() {
                        writeln!(out, "  {n} = {v}").ok();
                    }
                    continue;
                }
                if let Some(rest) = cmd.strip_prefix("p ") {
                    match vm.inspect(rest.trim()) {
                        Ok(v) => writeln!(out, "{v}").ok(),
                        Err(e) => writeln!(out, "{e}").ok(),
                    };
                    continue;
                }
                if let Some(rest) = cmd.strip_prefix("b ") {
                    if let Some(bp) = parse_break(rest, file) {
                        writeln!(out, "breakpoint {0}:{1}", bp.0, bp.1).ok();
                        breakpoints.insert(bp);
                    } else {
                        writeln!(out, "usage: b [file:]line").ok();
                    }
                    continue;
                }
                writeln!(out, "unknown command `{cmd}`").ok();
            }
        }
        match vm.exec_current_op() {
            Ok(Some(_)) => {
                writeln!(out, "done").ok();
                return Ok(());
            }
            Ok(None) => {}
            Err(e) => return Err(e.with_source(src)),
        }
    }
    Ok(())
}

fn show_loc(out: &mut impl Write, span: &Span, src: &str, file: &str) {
    writeln!(out, " --> {span}").ok();
    let line = if span.file == file || span.file == "<script>" {
        line_at(src, span.line)
    } else {
        None
    };
    if let Some(text) = line {
        writeln!(out, "{:>4} | {text}", span.line).ok();
    }
}

fn parse_break(s: &str, default_file: &str) -> Option<(String, u32)> {
    let s = s.trim();
    if let Some((f, n)) = s.rsplit_once(':') {
        let line = n.parse().ok()?;
        Some((f.to_string(), line))
    } else {
        let line = s.parse().ok()?;
        Some((default_file.to_string(), line))
    }
}

#[cfg(test)]
pub fn debug_source_scripted(src: &str, file: &str, actions: &[DebugAction]) -> Result<Vec<Span>> {
    let compiled = crate::compile_source(src, file)?;
    let mut vm = Vm::new_capture();
    vm.load_compiled(&compiled);
    vm.prepare_function(Rc::clone(&compiled.script));
    let mut paused = Vec::new();
    let mut it = actions.iter();
    let mut stepping = true;
    while let Some(span) = vm.peek_span() {
        if stepping {
            paused.push(span.clone());
            match it.next() {
                Some(DebugAction::Step) | None => stepping = true,
                Some(DebugAction::Continue) => stepping = false,
                Some(DebugAction::Quit) => break,
            }
        }
        if vm.exec_current_op()?.is_some() {
            break;
        }
        if !stepping {
            break;
        }
    }
    Ok(paused)
}
