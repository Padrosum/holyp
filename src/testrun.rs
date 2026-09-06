use crate::error::{Error, Result};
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
    let meta = leading_meta(&src);
    let out_path = path.with_extension("HC.out");
    let golden = if out_path.exists() {
        Some(fs::read_to_string(out_path)?)
    } else {
        None
    };

    let stdin = meta.stdin.as_deref().map(str::as_bytes);
    match crate::exec_file_opts(path, &meta.args, stdin) {
        Ok(got) => {
            if let Some(msg) = meta.expect_err {
                return Err(Error::msg(format!(
                    "expected error containing `{msg}`, ran ok"
                )));
            }
            if let Some(exp) = meta.expect_out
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
            if let Some(msg) = meta.expect_err {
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

struct Meta {
    expect_out: Option<String>,
    expect_err: Option<String>,
    args: Vec<String>,
    stdin: Option<String>,
}

fn leading_meta(src: &str) -> Meta {
    let mut meta = Meta {
        expect_out: None,
        expect_err: None,
        args: Vec::new(),
        stdin: None,
    };
    for line in src.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let Some(rest) = t.strip_prefix("//") else {
            break;
        };
        let rest = rest.trim();
        if let Some(v) = rest.strip_prefix("expect:") {
            meta.expect_out = Some(v.trim().to_string());
        } else if let Some(v) = rest.strip_prefix("error:") {
            meta.expect_err = Some(v.trim().to_string());
        } else if let Some(v) = rest.strip_prefix("args:") {
            meta.args = v.split_whitespace().map(str::to_string).collect();
        } else if let Some(v) = rest.strip_prefix("stdin:") {
            let raw = v.strip_prefix(' ').unwrap_or(v);
            meta.stdin = Some(raw.replace("\\n", "\n"));
        }
    }
    meta
}
