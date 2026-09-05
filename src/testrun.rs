use crate::error::{Error, Result};
use crate::exec_file;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct TestReport {
    pub passed: usize,
    pub failed: usize,
    pub failures: Vec<String>,
}

pub fn run_tests(dir: &Path, out: &mut impl Write) -> Result<TestReport> {
    if !dir.is_dir() {
        return Err(Error::msg(format!("not a directory: {}", dir.display())));
    }
    let mut files = collect_hc(dir);
    files.sort();
    if files.is_empty() {
        writeln!(out, "no .HC files in {}", dir.display()).ok();
        return Ok(TestReport {
            passed: 0,
            failed: 0,
            failures: Vec::new(),
        });
    }
    let mut report = TestReport {
        passed: 0,
        failed: 0,
        failures: Vec::new(),
    };
    for path in files {
        let rel = path
            .strip_prefix(dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        match run_one(&path) {
            Ok(()) => {
                writeln!(out, "ok   {rel}").ok();
                report.passed += 1;
            }
            Err(e) => {
                writeln!(out, "FAIL {rel}").ok();
                writeln!(out, "{e}").ok();
                report.failed += 1;
                report.failures.push(format!("{rel}: {e}"));
            }
        }
    }
    writeln!(out, "{} passed, {} failed", report.passed, report.failed).ok();
    Ok(report)
}

fn collect_hc(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_dir() {
            out.extend(collect_hc(&p));
        } else if p.extension().and_then(|e| e.to_str()) == Some("HC") {
            out.push(p);
        }
    }
    out
}

fn run_one(path: &Path) -> Result<()> {
    let src = fs::read_to_string(path)?;
    let expect_err = first_directive(&src, "error:");
    let expect_out = first_directive(&src, "expect:");
    let out_path = path.with_extension("HC.out");
    let golden = if out_path.exists() {
        Some(fs::read_to_string(out_path)?)
    } else {
        None
    };

    match exec_file(path) {
        Ok(got) => {
            if let Some(msg) = expect_err {
                return Err(Error::msg(format!(
                    "expected error containing `{msg}`, ran ok"
                )));
            }
            if let Some(exp) = expect_out
                && got.trim_end() != exp.trim_end()
            {
                return Err(Error::msg(format!(
                    "output mismatch\nexpected: {exp:?}\nactual:   {got:?}"
                )));
            }
            if let Some(g) = golden
                && got != g
            {
                return Err(Error::msg(format!(
                    "output mismatch vs {}\nexpected: {g:?}\nactual:   {got:?}",
                    path.with_extension("HC.out").display()
                )));
            }
            Ok(())
        }
        Err(e) => {
            let text = e.to_string();
            if let Some(msg) = expect_err {
                if text.contains(&msg) {
                    return Ok(());
                }
                return Err(Error::msg(format!(
                    "error did not contain `{msg}`:\n{text}"
                )));
            }
            Err(e)
        }
    }
}

fn first_directive(src: &str, key: &str) -> Option<String> {
    for line in src.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(rest) = t.strip_prefix("//") {
            let rest = rest.trim();
            if let Some(v) = rest.strip_prefix(key) {
                return Some(v.trim().to_string());
            }
        }
        break;
    }
    None
}
