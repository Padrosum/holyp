use crate::ast::*;
use crate::value::{Function, Op};

pub fn dump_program(program: &Program) -> String {
    let mut out = String::from("program\n");
    for item in &program.items {
        dump_item(&mut out, item, 1);
    }
    out
}

fn pad(out: &mut String, depth: usize) {
    out.push_str(&"  ".repeat(depth));
}

fn dump_item(out: &mut String, item: &Item, depth: usize) {
    match item {
        Item::Include { path, .. } => {
            pad(out, depth);
            out.push_str(&format!("#include \"{path}\"\n"));
        }
        Item::Exe { items, .. } => {
            pad(out, depth);
            out.push_str("#exe\n");
            for it in items {
                dump_item(out, it, depth + 1);
            }
        }
        Item::Class(c) => {
            pad(out, depth);
            let kind = if c.is_union { "union" } else { "class" };
            out.push_str(&format!("{kind} {}\n", c.name));
            for f in &c.fields {
                pad(out, depth + 1);
                out.push_str(&format!("{} {}\n", f.ty, f.name));
            }
            for m in &c.methods {
                dump_item(out, &Item::Function(m.clone()), depth + 1);
            }
        }
        Item::Function(f) => {
            pad(out, depth);
            let params: Vec<String> = f
                .params
                .iter()
                .map(|p| {
                    if let Some(d) = &p.default {
                        format!("{} {} = {}", p.ty, p.name, dump_expr(d))
                    } else {
                        format!("{} {}", p.ty, p.name)
                    }
                })
                .collect();
            let mut sig = format!("fn {}({}) -> {}", f.name, params.join(", "), f.ret);
            if f.variadic {
                sig.push_str(" ...");
            }
            if f.body.is_none() {
                sig.push_str("  (forward)");
            }
            out.push_str(&sig);
            out.push('\n');
            if let Some(body) = &f.body {
                for s in body {
                    dump_stmt(out, s, depth + 1);
                }
            }
        }
        Item::Stmt(s) => dump_stmt(out, s, depth),
    }
}

fn dump_stmt(out: &mut String, stmt: &Stmt, depth: usize) {
    match stmt {
        Stmt::Empty => {
            pad(out, depth);
            out.push_str(";\n");
        }
        Stmt::Block(ss) => {
            pad(out, depth);
            out.push_str("{\n");
            for s in ss {
                dump_stmt(out, s, depth + 1);
            }
            pad(out, depth);
            out.push_str("}\n");
        }
        Stmt::Var(decl) => {
            for v in &decl.vars {
                pad(out, depth);
                out.push_str(&format!("var {} {}", v.ty, v.name));
                if let Some(init) = &v.init {
                    out.push_str(&format!(" = {}", dump_expr(init)));
                }
                out.push('\n');
            }
        }
        Stmt::Expr(e) => {
            pad(out, depth);
            out.push_str(&format!("expr {}\n", dump_expr(e)));
        }
        Stmt::Print { fmt, args, .. } => {
            pad(out, depth);
            let mut bits = Vec::new();
            if let Some(f) = fmt {
                bits.push(dump_expr(f));
            }
            bits.extend(args.iter().map(dump_expr));
            out.push_str(&format!("print {}\n", bits.join(", ")));
        }
        Stmt::PutChars(e) => {
            pad(out, depth);
            out.push_str(&format!("putchars {}\n", dump_expr(e)));
        }
        Stmt::If {
            cond,
            then_b,
            else_b,
        } => {
            pad(out, depth);
            out.push_str(&format!("if {}\n", dump_expr(cond)));
            dump_stmt(out, then_b, depth + 1);
            if let Some(e) = else_b {
                pad(out, depth);
                out.push_str("else\n");
                dump_stmt(out, e, depth + 1);
            }
        }
        Stmt::While { cond, body } => {
            pad(out, depth);
            out.push_str(&format!("while {}\n", dump_expr(cond)));
            dump_stmt(out, body, depth + 1);
        }
        Stmt::DoWhile { body, cond } => {
            pad(out, depth);
            out.push_str("do\n");
            dump_stmt(out, body, depth + 1);
            pad(out, depth);
            out.push_str(&format!("while {}\n", dump_expr(cond)));
        }
        Stmt::For {
            init,
            cond,
            incr,
            body,
        } => {
            pad(out, depth);
            out.push_str("for\n");
            if let Some(i) = init {
                dump_stmt(out, i, depth + 1);
            }
            if let Some(c) = cond {
                pad(out, depth + 1);
                out.push_str(&format!("cond {}\n", dump_expr(c)));
            }
            if let Some(i) = incr {
                pad(out, depth + 1);
                out.push_str(&format!("incr {}\n", dump_expr(i)));
            }
            dump_stmt(out, body, depth + 1);
        }
        Stmt::Switch { expr, cases, .. } => {
            pad(out, depth);
            out.push_str(&format!("switch {}\n", dump_expr(expr)));
            for arm in cases {
                dump_arm(out, arm, depth + 1);
            }
        }
        Stmt::Return(e) => {
            pad(out, depth);
            match e {
                Some(e) => out.push_str(&format!("return {}\n", dump_expr(e))),
                None => out.push_str("return\n"),
            }
        }
        Stmt::Break => {
            pad(out, depth);
            out.push_str("break\n");
        }
        Stmt::Goto(n) => {
            pad(out, depth);
            out.push_str(&format!("goto {n}\n"));
        }
        Stmt::Label(n) => {
            pad(out, depth);
            out.push_str(&format!("{n}:\n"));
        }
        Stmt::Try { body, catch_b } => {
            pad(out, depth);
            out.push_str("try\n");
            dump_stmt(out, body, depth + 1);
            pad(out, depth);
            out.push_str("catch\n");
            dump_stmt(out, catch_b, depth + 1);
        }
        Stmt::Throw(e) => {
            pad(out, depth);
            match e {
                Some(e) => out.push_str(&format!("throw {}\n", dump_expr(e))),
                None => out.push_str("throw\n"),
            }
        }
        Stmt::Function(f) => {
            pad(out, depth);
            out.push_str(&format!("nested-fn {}\n", f.name));
            if let Some(body) = &f.body {
                for s in body {
                    dump_stmt(out, s, depth + 1);
                }
            }
        }
        Stmt::Assert { expr, .. } => {
            pad(out, depth);
            out.push_str(&format!("assert {}\n", dump_expr(expr)));
        }
    }
}

fn dump_arm(out: &mut String, arm: &SwitchArm, depth: usize) {
    match arm {
        SwitchArm::Case { from, to, body } => {
            pad(out, depth);
            match (from, to) {
                (None, _) => out.push_str("case:\n"),
                (Some(a), None) => out.push_str(&format!("case {}:\n", dump_expr(a))),
                (Some(a), Some(b)) => {
                    out.push_str(&format!("case {}...{}:\n", dump_expr(a), dump_expr(b)))
                }
            }
            for s in body {
                dump_stmt(out, s, depth + 1);
            }
        }
        SwitchArm::Default { body } => {
            pad(out, depth);
            out.push_str("default:\n");
            for s in body {
                dump_stmt(out, s, depth + 1);
            }
        }
        SwitchArm::Start {
            prologue,
            arms,
            epilogue,
        } => {
            pad(out, depth);
            out.push_str("start:\n");
            for s in prologue {
                dump_stmt(out, s, depth + 1);
            }
            for a in arms {
                dump_arm(out, a, depth + 1);
            }
            pad(out, depth);
            out.push_str("end:\n");
            for s in epilogue {
                dump_stmt(out, s, depth + 1);
            }
        }
    }
}

fn dump_expr(expr: &Expr) -> String {
    match expr {
        Expr::Int(n, _) => n.to_string(),
        Expr::Float(n, _) => n.to_string(),
        Expr::Str(s, _) => format!("{s:?}"),
        Expr::Char(n, _) => format!("'{n}'"),
        Expr::Bool(b, _) => {
            if *b {
                "TRUE".into()
            } else {
                "FALSE".into()
            }
        }
        Expr::Ident(n, _) => n.clone(),
        Expr::LastClass(_) => "lastclass".into(),
        Expr::Unary { op, expr, .. } => format!("({op:?} {})", dump_expr(expr)),
        Expr::Binary {
            op, left, right, ..
        } => format!("({op:?} {} {})", dump_expr(left), dump_expr(right)),
        Expr::CmpChain { operands, ops, .. } => {
            let mut s = dump_expr(&operands[0]);
            for (op, rhs) in ops.iter().zip(operands.iter().skip(1)) {
                s.push_str(&format!(" {op:?} {}", dump_expr(rhs)));
            }
            s
        }
        Expr::Assign {
            op, target, value, ..
        } => format!("({op:?} {} {})", dump_expr(target), dump_expr(value)),
        Expr::Call { callee, args, .. } => {
            let a: Vec<_> = args
                .iter()
                .map(|x| x.as_ref().map(dump_expr).unwrap_or_default())
                .collect();
            format!("{}({})", dump_expr(callee), a.join(", "))
        }
        Expr::Index { base, index, .. } => {
            format!("{}[{}]", dump_expr(base), dump_expr(index))
        }
        Expr::Field { base, name, .. } => format!("{}.{name}", dump_expr(base)),
        Expr::SizeofType(ty, _) => format!("sizeof({ty})"),
        Expr::SizeofExpr(e, _) => format!("sizeof({})", dump_expr(e)),
        Expr::Offset { class, member, .. } => format!("offset({class}.{member})"),
        Expr::Cast { ty, expr, .. } => format!("({ty}){}", dump_expr(expr)),
        Expr::Ternary {
            cond,
            then_e,
            else_e,
            ..
        } => format!(
            "({} ? {} : {})",
            dump_expr(cond),
            dump_expr(then_e),
            dump_expr(else_e)
        ),
    }
}

/// (pops, pushes) — approximate; jumps keep the peeked value.
pub fn stack_effect(op: &Op) -> i32 {
    match op {
        Op::Const(_) | Op::Nil | Op::True | Op::False => 1,
        Op::Pop => -1,
        Op::Dup => 1,
        Op::GetLocal(_) | Op::GetGlobal(_) | Op::GetUpvalue { .. } => 1,
        Op::SetLocal(_) | Op::SetGlobal(_) | Op::SetUpvalue { .. } => 0,
        Op::DefineGlobal(_) => -1,
        Op::Add
        | Op::Sub
        | Op::Mul
        | Op::Div
        | Op::Mod
        | Op::Pow
        | Op::BitAnd
        | Op::BitOr
        | Op::BitXor
        | Op::Shl
        | Op::Shr
        | Op::Eq
        | Op::Ne
        | Op::Lt
        | Op::Le
        | Op::Gt
        | Op::Ge
        | Op::LogXor => -1,
        Op::Neg | Op::Not | Op::BitNot | Op::Truncate(_) => 0,
        Op::Jump(_) => 0,
        Op::JumpIfFalse(_) | Op::JumpIfTrue(_) => 0,
        Op::JumpIfEq(_) => -1,
        Op::JumpIfRange(_) => -2,
        Op::CallName { argc, .. } => -(*argc as i32) + 1,
        Op::Call(argc) => -(*argc as i32),
        Op::Return => -1,
        Op::Print(n) => -(*n as i32) - 1,
        Op::PutChars => -1,
        Op::AddrLocal(_) | Op::AddrGlobal(_) | Op::AddrFun(_) | Op::AddrUpvalue { .. } => 1,
        Op::Load | Op::AsF64 => 0,
        Op::Store => -1,
        Op::PtrIdx => -1,
        Op::PtrOff(_) | Op::SetWidth { .. } => 0,
        Op::Swap => 0,
        Op::TryPush(_) | Op::TryPop => 0,
        Op::Throw => -1,
        Op::GetExcept | Op::GetCatchExcept => 1,
        Op::SetExcept | Op::SetCatchExcept => 0,
    }
}

pub fn disassemble_function(func: &Function) -> String {
    let mut out = format!(
        "== {} arity={} frame={} ==\n",
        func.name, func.arity, func.frame_size
    );
    let mut depth: i32 = 0;
    for (i, op) in func.chunk.ops.iter().enumerate() {
        let span = &func.chunk.spans[i];
        let delta = stack_effect(op);
        let before = depth;
        depth = (depth + delta).max(0);
        let sign = if delta >= 0 {
            format!("+{delta}")
        } else {
            delta.to_string()
        };
        out.push_str(&format!(
            "{i:04}  {span}  {op_s:<32}  ; {sign:<3} depth {before}->{depth}\n",
            op_s = format!("{op:?}")
        ));
    }
    out
}

pub fn disassemble_all(compiled: &crate::compiler::Compiled) -> String {
    let mut s = disassemble_function(&compiled.script);
    let mut names: Vec<_> = compiled.functions.keys().cloned().collect();
    names.sort();
    for n in names {
        s.push('\n');
        s.push_str(&disassemble_function(&compiled.functions[&n]));
    }
    s
}
