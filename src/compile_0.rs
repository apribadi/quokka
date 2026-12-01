//! lowering pass
//!
//! abstract syntax tree -> linearized bytecode + item references

// #![allow(warnings)]

use crate::ast;
use crate::ast::Expr;
use crate::ast::Stmt;
use crate::prelude::*;
use crate::ssa_0 as ssa;
use crate::ssa_0::Inst;
use crate::symbol::Symbol;

pub fn compile(item_list: &[ast::Item]) -> ssa::Module {
  let mut ctx = Ctx::new();

  for ast::Item::Fun(f) in item_list.iter() {
    let name = f.name;
    let pos = ctx.out.code.len();
    ctx.scope.enter();
    let _ = ctx.out.emit_label(f.args.len());
    for (i, s) in f.args.iter().enumerate() {
      let x = ctx.out.emit(Inst::Pop(i));
      if let Some(s) = s.name {
        ctx.scope.bind(s, Referent::Value(x))
      }
    }
    ctx.compile_block_tail(&f.body);
    ctx.scope.leave();
    let len = ctx.out.code.len() - pos;
    ctx.out.funs.push(ssa::FunDef { name, pos, len });
  }

  ssa::Module {
    funs: ctx.out.funs.into_boxed_slice(),
    code: ctx.out.code.into_boxed_slice(),
  }
}

type Value = usize;
type Local = usize;

#[derive(Clone, Copy)]
enum Referent {
  Local(Local),
  Value(Value),
}

#[derive(Clone, Copy)]
struct Point {
  instp: usize,
  index: usize,
  arity: Option<usize>,
}

const DUMMY: usize = usize::MAX;

#[derive(Clone, Copy)]
struct Label {
  instp: usize, // instruction pointer
  arity: usize,
}

enum LoopKind {
  TopLevel,
  NonTail { head: Label, break_count: usize },
  Tail { head: Label },
}

struct Ctx {
  stack: StackCtx,
  loops: LoopsCtx,
  scope: ScopeCtx,
  out: Out,
}

struct StackCtx {
  value: Vec<Value>,
  point: Vec<Point>,
  other: Vec<Point>,
}

struct LoopsCtx {
  kind: LoopKind,
  stack: Vec<LoopKind>,
  break_stack: Vec<Point>,
}

struct ScopeCtx {
  table: HashMap<Symbol, Referent>,
  stack: Vec<usize>,
  entry_count: usize,
  entry: Vec<(Symbol, Option<Referent>)>,
}

struct Out {
  block_label: usize,
  funs: Vec<ssa::FunDef>,
  code: Vec<ssa::Inst>,
}

trait IntoWhat: Sized {
  type What;

  fn yield_value(_: &mut Ctx, _: Value, _: Self) -> Self::What;

  fn yield_tuple(_: &mut Ctx, _: Value, _: Self) -> Self::What;

  fn yield_point_list(_: &mut Ctx, _: usize, _: Self) -> Self::What;
}

struct IntoValue;

impl IntoWhat for IntoValue {
  type What = Value;

  fn yield_value(_: &mut Ctx, value: Value, _: Self) -> Self::What {
    value
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    if arity == 1 {
      ctx.stack.value.pop().unwrap()
    } else {
      // error, arity mismatch
      let _ = ctx.stack.value.pop_list(arity);
      let _ = ctx.out.emit(Inst::Fail);
      let _ = ctx.out.emit_label(1);
      ctx.out.emit(Inst::Pop(0))
    }
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, _: Self) -> Self::What {
    let a = ctx.out.emit_label(1);
    for p in ctx.stack.point.pop_list(point_count) {
      ctx.out.patch(p, a)
    }
    ctx.out.emit(Inst::Pop(0))
  }
}

struct IntoTuple(usize);

impl IntoWhat for IntoTuple {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, into: Self) -> Self::What {
    if into.0 == 1 {
      ctx.stack.value.push(value);
    } else {
      // error, arity mismatch
      let _ = ctx.out.emit(Inst::Fail);
      let _ = ctx.out.emit_label(into.0);
      for i in 0 .. into.0 {
        ctx.stack.value.push(ctx.out.emit(Inst::Pop(i)));
      }
    }
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, into: Self) -> Self::What {
    if into.0 != arity {
      // error, arity mismatch
      let _ = ctx.stack.value.pop_list(arity);
      let _ = ctx.out.emit(Inst::Fail);
      let _ = ctx.out.emit_label(into.0);
      for i in 0 .. into.0 {
        ctx.stack.value.push(ctx.out.emit(Inst::Pop(i)));
      }
    }
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, into: Self) -> Self::What {
    let a = ctx.out.emit_label(into.0);
    for p in ctx.stack.point.pop_list(point_count) {
      ctx.out.patch(p, a)
    }
    for i in 0 .. into.0 {
      ctx.stack.value.push(ctx.out.emit(Inst::Pop(i)));
    }
  }
}

struct IntoNil;

impl IntoWhat for IntoNil {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, _: Self) -> Self::What {
    // error, arity mismatch
    let _ = value;
    let _ = ctx.out.emit(Inst::Fail);
    let _ = ctx.out.emit_label(0);
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    if arity != 0 {
      // error, arity mismatch
      let _ = ctx.stack.value.pop_list(arity);
      let _ = ctx.out.emit(Inst::Fail);
      let _ = ctx.out.emit_label(0);
    }
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, _: Self) -> Self::What {
    let a = ctx.out.emit_label(0);
    for p in ctx.stack.point.pop_list(point_count) {
      ctx.out.patch(p, a)
    }
  }
}

struct IntoTail;

impl IntoWhat for IntoTail {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, _: Self) -> Self::What {
    ctx.out.emit_puts([value]);
    let _ = ctx.out.emit(Inst::Ret);
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    let _ = arity;
    let _ = ctx;
    unimplemented!()
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, _: Self) -> Self::What {
    let _ = point_count;
    let _ = ctx;
    unimplemented!()
  }
}

struct IntoPointList;

impl IntoWhat for IntoPointList {
  type What = usize;

  fn yield_value(ctx: &mut Ctx, value: Value, _: Self) -> Self::What {
    ctx.out.emit_puts([value]);
    ctx.stack.point.push(ctx.out.emit_jump(1));
    1
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    ctx.out.emit_puts(ctx.stack.value.pop_list(arity));
    ctx.stack.point.push(ctx.out.emit_jump(arity));
    1
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, _: Self) -> Self::What {
    let _ = ctx;
    point_count
  }
}

struct IntoBackEdge(Label);

impl IntoWhat for IntoBackEdge {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, into: Self) -> Self::What {
    ctx.out.emit_puts([value]);
    let p = ctx.out.emit_jump(1);
    ctx.out.patch(p, into.0);
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, into: Self) -> Self::What {
    ctx.out.emit_puts(ctx.stack.value.pop_list(arity));
    let p = ctx.out.emit_jump(arity);
    ctx.out.patch(p, into.0);
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, into: Self) -> Self::What {
    for p in ctx.stack.point.pop_list(point_count) {
      ctx.out.patch(p, into.0)
    }
  }
}

/*
struct IntoBranch;

impl IntoWhat for IntoBranch {
  type What = (usize, usize);

  fn yield_value(ctx: &mut Ctx, value: Value, into: Self) -> Self::What {
    let p = ctx.out.emit_cond(value);
    ctx.stack.point.push(p.0);
    ctx.stack.other.push(p.1);
    (1, 1)
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    let x = IntoValue.yield_tuple(arity, ctx);
    self.yield_value(x, ctx)
  }

  fn yield_point_list(ctx: &mut Ctx, point_count: usize, _: Self) -> Self::What {
    let x = IntoValue.yield_point_list(point_count, ctx);
    self.yield_value(x, ctx)
  }
}
*/

impl LoopsCtx {
  fn enter(&mut self, head: Label) {
    self.stack.push(replace(
      &mut self.kind,
      LoopKind::NonTail {
        head,
        break_count: 0,
      },
    ));
  }

  fn leave(&mut self, points: &mut Vec<Point>) -> usize {
    match replace(&mut self.kind, self.stack.pop().unwrap()) {
    | LoopKind::NonTail { break_count, .. } => {
      for p in self.break_stack.pop_list(break_count) {
        points.push(p);
      }
      break_count
    }
    | _ => unreachable!(),
    }
  }

  fn enter_tail(&mut self, head: Label) {
    self.stack.push(replace(&mut self.kind, LoopKind::Tail { head }));
  }

  fn leave_tail(&mut self) {
    match replace(&mut self.kind, self.stack.pop().unwrap()) {
    | LoopKind::Tail { .. } => (),
    | _ => unreachable!(),
    }
  }
}

impl ScopeCtx {
  fn enter(&mut self) {
    let n = replace(&mut self.entry_count, 0);
    self.stack.push(n);
  }

  fn leave(&mut self) {
    let n = replace(&mut self.entry_count, self.stack.pop().unwrap());
    for (s, x) in self.entry.pop_list(n) {
      if let Some(x) = x {
        self.table.insert(s, x);
      } else {
        self.table.remove(&s);
      }
    }
  }

  fn bind(&mut self, s: Symbol, x: Referent) {
    let y = self.table.insert(s, x);
    self.entry_count += 1;
    self.entry.push((s, y));
  }

  fn lookup(&self, s: Symbol) -> Option<&Referent> {
    self.table.get(&s)
  }
}

impl Out {
  fn emit(&mut self, inst: Inst) -> usize {
    self.code.emit(inst)
  }

  fn emit_call(&mut self, value: usize) -> Point {
    Point {
      instp: self.emit(Inst::Call(value, DUMMY)),
      index: 0,
      arity: None,
    }
  }

  fn emit_jump(&mut self, arity: usize) -> Point {
    Point {
      instp: self.emit(Inst::Jump(DUMMY)),
      index: 0,
      arity: Some(arity),
    }
  }

  fn emit_cond(&mut self, value: usize) -> (Point, Point) {
    let i = self.emit(Inst::Cond(value, DUMMY, DUMMY));
    let p = Point { instp: i, index: 0, arity: Some(0) };
    let q = Point { instp: i, index: 1, arity: Some(0) };
    (p, q)
  }

  fn emit_label(&mut self, arity: usize) -> Label {
    let i = self.emit(Inst::Label(arity, 0));
    self.block_label = i;
    Label { instp: i, arity }
  }

  fn patch(&mut self, p: Point, a: Label) {
    if let Some(n) = p.arity && n != a.arity {
      // arity mismatch
      self.code[p.instp] = Inst::Fail;
    } else {
      match (&mut self.code[p.instp], p.index) {
      | (&mut Inst::Jump(ref mut point), 0) => {
        *point = a.instp;
      }
      | (&mut Inst::Cond(_, ref mut point, _), 0) => {
        *point = a.instp;
      }
      | (&mut Inst::Cond(_, _, ref mut point), 1) => {
        *point = a.instp;
      }
      | (&mut Inst::Call(_, ref mut point), 0) => {
        *point = a.instp;
      }
      | (&mut Inst::Fail, _) => (),
      | _ => unreachable!(),
      }
    }
  }

  fn emit_succ(&mut self, p: Point, n: usize) -> Label {
    let a = self.emit_label(n);
    self.patch(p, a);
    a
  }

  fn emit_join(&mut self, arity: usize, ps: impl IntoIterator<Item = Point>) -> Label {
    let a = self.emit_label(arity);
    for p in ps {
      self.patch(p, a);
    }
    a
  }

  fn emit_puts(&mut self, xs: impl IntoIterator<Item = Value>) {
    let Inst::Label(_, n) = self.code[self.block_label] else {
      unreachable!()
    };
    let mut i = n;
    for x in xs {
      let _ = self.emit(Inst::Put(i, x));
      i += 1;
    }
    let Inst::Label(_, ref mut n) = self.code[self.block_label] else {
      unreachable!()
    };
    *n = i;
  }

  fn emit_cmp(&mut self, op: ast::Cmp, x: Value, y: Value) -> Value {
    let op =
      match op {
      | ast::Cmp::Eq => ssa::Cmp::Eq,
      | ast::Cmp::Le => ssa::Cmp::Le,
      | ast::Cmp::Lt => ssa::Cmp::Lt,
      | ast::Cmp::Ne => {
        let z = self.emit(Inst::Cmp(ssa::Cmp::Eq, x, y));
        return self.emit(Inst::Not(z));
      }
      | ast::Cmp::Ge => {
        return self.emit(Inst::Cmp(ssa::Cmp::Le, y, x));
      }
      | ast::Cmp::Gt => {
        return self.emit(Inst::Cmp(ssa::Cmp::Lt, y, x));
      }
      };
    self.emit(Inst::Cmp(op, x, y))
  }

  fn emit_op1(&mut self, op: ast::Op1, x: Value) -> Value {
    let op =
      match op {
      | ast::Op1::BitComplement => ssa::Op1::BitComplement,
      | ast::Op1::Neg => ssa::Op1::Neg,
      };
    self.emit(Inst::Op1(op, x))
  }

  fn emit_op2(&mut self, op: ast::Op2, x: Value, y: Value) -> Value {
    let op =
      match op {
      | ast::Op2::Add => ssa::Op2::Add,
      | ast::Op2::BitAnd => ssa::Op2::BitAnd,
      | ast::Op2::BitOr => ssa::Op2::BitOr,
      | ast::Op2::BitXor => ssa::Op2::BitXor,
      | ast::Op2::Div => ssa::Op2::Div,
      | ast::Op2::Mul => ssa::Op2::Mul,
      | ast::Op2::Rem => ssa::Op2::Rem,
      | ast::Op2::Shl => ssa::Op2::Shl,
      | ast::Op2::Shr => ssa::Op2::Shr,
      | ast::Op2::Sub => ssa::Op2::Sub,
      };
    self.emit(Inst::Op2(op, x, y))
  }
}

/*
trait Yield<I> {
  type What;

  fn yield_value(&mut self, x: Value, into: I) -> Self::What;
}

impl Yield<IntoValue> for Ctx {
  type What = Value;

  fn yield_value(&mut self, value: Value, _: IntoValue) -> Self::What {
    value
  }
}

impl Yield<IntoTuple> for Ctx {
  type What = ();

  fn yield_value(&mut self, value: Value, IntoTuple(arity): IntoTuple) -> Self::What {
    if arity == 1 {
      self.stack.value.push(value);
    } else {
      // error, arity mismatch
      let _ = self.out.emit(Inst::Fail);
      let _ = self.out.emit_label(arity);
      for i in 0 .. arity {
        self.stack.value.push(self.out.emit(Inst::Pop(i)));
      }
    }
  }
}

impl Yield<IntoPointList> for Ctx {
  type What = usize;

  fn yield_value(&mut self, value: Value, _: IntoPointList) -> Self::What {
    self.out.emit_puts([value]);
    self.stack.point.push(self.out.emit_jump(1));
    1
  }
}

impl Yield<IntoBackEdge> for Ctx {
  type What = ();

  fn yield_value(&mut self, value: Value, _: IntoBackEdge) -> Self::What {
    let _ = value;
    unimplemented!()
  }
}

impl Yield<IntoNil> for Ctx {
  type What = ();

  fn yield_value(&mut self, value: Value, _: IntoNil) -> Self::What {
    // error, arity mismatch
    let _ = value;
    let _ = self.out.emit(Inst::Fail);
    let _ = self.out.emit_label(0);
  }
}
*/

impl Ctx {
  fn new() -> Self {
    Self {
      stack: StackCtx {
        value: Vec::new(),
        point: Vec::new(),
        other: Vec::new(),
      },
      loops: LoopsCtx {
        kind: LoopKind::TopLevel,
        stack: Vec::new(),
        break_stack: Vec::new(),
      },
      scope: ScopeCtx {
        table: HashMap::new(),
        stack: Vec::new(),
        entry_count: 0,
        entry: Vec::new(),
      },
      out: Out {
        block_label: 0,
        funs: Vec::new(),
        code: Vec::new(),
      },
    }
  }

  fn yield_value<I: IntoWhat>(&mut self, x: Value, into: I) -> I::What {
    I::yield_value(self, x, into)
  }

  fn yield_tuple<I: IntoWhat>(&mut self, n: usize, into: I) -> I::What {
    I::yield_tuple(self, n, into)
  }

  fn yield_point_list<I: IntoWhat>(&mut self, n: usize, into: I) -> I::What {
    I::yield_point_list(self, n, into)
  }

  fn compile_call<I: IntoWhat>(&mut self, f: &Expr, x: &[Expr], into: I) -> I::What {
    for x in x.iter() {
      let x = self.compile_expr(x, IntoValue);
      self.stack.value.push(x);
    }
    let f = self.compile_expr(f, IntoValue); // NB: evaluated *after* args
    self.out.emit_puts(self.stack.value.pop_list(x.len()));
    let p = self.out.emit_call(f);
    self.stack.point.push(p);
    self.yield_point_list(1, into)
  }

  fn compile_expr<I: IntoWhat>(&mut self, expr: &Expr, into: I) -> I::What {
    match expr {
    | &Expr::Call(ref e) => {
      let (ref f, ref x) = **e;
      self.compile_call(f, x, into)
    }
    | &Expr::Fail => {
      let _ = self.out.emit(Inst::Fail);
      self.yield_point_list(0, into)
    }
    | &Expr::If(ref e) => {
      let (ref x, ref ys) = **e;
      /*
      let x = self.compile_expr(x, IntoBranch);
      let _ = self.out.emit_join(0, self.stack.other.pop_list(x.1));
      let n = self.compile_block(ys, IntoPointList);
      self.yield_point_list(x.0 + n, into)
        */
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      self.stack.point.push(p.0); // false
      let _ = self.out.emit_succ(p.1, 0); // true
      let n = self.compile_block(ys, IntoPointList);
      self.yield_point_list(1 + n, into)
    }
    | &Expr::IfElse(ref e) => {
      let (ref x, ref ys, ref zs) = **e;
      /*
      let x = self.compile_expr(x, IntoBranch);
      let _ = self.out.emit_join(0, self.stack.point.pop_list(x.0)); // false
      let m = self.compile_block(zs, IntoPointList);
      let _ = self.out.emit_join(0, self.stack.other.pop_list(x.1)); // true
      let n = self.compile_block(ys, IntoPointList);
      self.yield_point_list(m + n, into)
      */
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0); // false
      let m = self.compile_block(zs, IntoPointList);
      let _ = self.out.emit_succ(p.1, 0); // true
      let n = self.compile_block(ys, IntoPointList);
      self.yield_point_list(m + n, into)
    }
    | &Expr::GetField(ref e) => {
      let (ref x, s) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.out.emit(Inst::GetField(x, s));
      self.yield_value(y, into)
    }
    | &Expr::GetIndex(ref e) => {
      let (ref x, ref y) = **e;
      let y = self.compile_expr(y, IntoValue);
      let x = self.compile_expr(x, IntoValue);
      let z = self.out.emit(Inst::GetIndex(x, y));
      self.yield_value(z, into)
    }
    | &Expr::LiteralBool(x) => {
      let y = self.out.emit(Inst::ConstBool(x));
      self.yield_value(y, into)
    }
    | &Expr::LiteralI64(x) => {
      let y = self.out.emit(Inst::ConstI64(x));
      self.yield_value(y, into)
    }
    | &Expr::Loop(ref xs) => {
      let p = self.out.emit_jump(0);
      let a = self.out.emit_succ(p, 0);
      self.loops.enter(a);
      self.scope.enter();
      self.compile_block(xs, IntoBackEdge(a));
      self.scope.leave();
      let n = self.loops.leave(&mut self.stack.point);
      self.yield_point_list(n, into)
    }
    | &Expr::Cmp(ref e) => {
      let (op, ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.compile_expr(y, IntoValue);
      let z = self.out.emit_cmp(op, x, y);
      self.yield_value(z, into)
    }
    | &Expr::Not(ref x) => {
      let x = self.compile_expr(x, IntoValue);
      let y = self.out.emit(Inst::Not(x));
      self.yield_value(y, into)
    }
    | &Expr::Op1(ref e) => {
      let (op, ref x) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.out.emit_op1(op, x);
      self.yield_value(y, into)
    }
    | &Expr::Op2(ref e) => {
      let (op, ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.compile_expr(y, IntoValue);
      let z = self.out.emit_op2(op, x, y);
      self.yield_value(z, into)
    }
    | &Expr::ShortCircuitAnd(ref e) => {
      let (ref x, ref y) = **e;
      /*
      let x = self.compile_expr(x, IntoBranch);
      let _ = self.out.emit_join(0, self.stack.point.pop_list(x.0));
      let z = self.out.emit(Inst::ConstBool(false));
      self.out.emit_puts([z]);
      self.stack.point.push(self.out.emit_jump(1));
      let _ = self.out.emit_join(0, self.stack.other.pop_list(x.1));
      let n = self.compile_expr(y, IntoPointList);
      self.yield_point_list(1 + n, into)
      */
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0);
      let z = self.out.emit(Inst::ConstBool(false));
      self.out.emit_puts([z]);
      self.stack.point.push(self.out.emit_jump(1));
      let _ = self.out.emit_succ(p.1, 0);
      let n = self.compile_expr(y, IntoPointList);
      self.yield_point_list(1 + n, into)
    }
    | &Expr::ShortCircuitOr(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0);
      let n = self.compile_expr(y, IntoPointList);
      let _ = self.out.emit_succ(p.1, 0);
      let z = self.out.emit(Inst::ConstBool(true));
      self.out.emit_puts([z]);
      self.stack.point.push(self.out.emit_jump(1));
      self.yield_point_list(n + 1, into)
    }
    | &Expr::Variable(s) => {
      let x =
        match self.scope.lookup(s) {
        | None => self.out.emit(Inst::Const(s)),
        | Some(&Referent::Local(v)) => self.out.emit(Inst::GetLocal(v)),
        | Some(&Referent::Value(x)) => x,
        };
      self.yield_value(x, into)
    }
    }
  }

  fn compile_expr_tail(&mut self, expr: &Expr) {
    match expr {
    | &Expr::Call(ref e) => {
      let (ref f, ref args) = **e;
      for x in args.iter() {
        let x = self.compile_expr(x, IntoValue);
        self.stack.value.push(x);
      }
      let f = self.compile_expr(f, IntoValue); // NB: evaluate *after* args
      self.out.emit_puts(self.stack.value.pop_list(args.len()));
      let _ = self.out.emit(Inst::TailCall(f));
    }
    | &Expr::Fail => {
      let _ = self.out.emit(Inst::Fail);
    }
    | &Expr::If(ref e) => {
      let (ref x, ref ys) = **e;
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0); // false
      let _ = self.out.emit(Inst::Ret);
      let _ = self.out.emit_succ(p.1, 0);
      self.compile_block_tail(ys);
    }
    | &Expr::IfElse(ref e) => {
      let (ref x, ref ys, ref zs) = **e;
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0); // false
      self.compile_block_tail(zs);
      let _ = self.out.emit_succ(p.1, 0); // true
      self.compile_block_tail(ys);
    }
    | &Expr::Loop(ref xs) => {
      let p = self.out.emit_jump(0);
      let a = self.out.emit_succ(p, 0);
      self.loops.enter_tail(a);
      self.scope.enter();
      self.compile_block(xs, IntoBackEdge(a));
      self.scope.leave();
      self.loops.leave_tail();
    }
    | &Expr::ShortCircuitAnd(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0);
      let z = self.out.emit(Inst::ConstBool(false));
      self.out.emit_puts([z]);
      let _ = self.out.emit(Inst::Ret);
      let _ = self.out.emit_succ(p.1, 0);
      self.compile_expr_tail(y);
    }
    | &Expr::ShortCircuitOr(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      let _ = self.out.emit_succ(p.0, 0);
      self.compile_expr_tail(y);
      let _ = self.out.emit_succ(p.1, 0);
      let z = self.out.emit(Inst::ConstBool(true));
      self.out.emit_puts([z]);
      let _ = self.out.emit(Inst::Ret);
    }
    | &Expr::LiteralBool(..)
    | &Expr::LiteralI64(..)
    | &Expr::GetField(..)
    | &Expr::GetIndex(..)
    | &Expr::Cmp(..)
    | &Expr::Not(..)
    | &Expr::Op1(..)
    | &Expr::Op2(..)
    | &Expr::Variable(..) => {
      let x = self.compile_expr(expr, IntoValue);
      self.out.emit_puts([x]);
      let _ = self.out.emit(Inst::Ret);
    }
    }
  }

  fn compile_stmt<I: IntoWhat>(&mut self, stmt: &Stmt, into: I) -> I::What {
    match stmt {
    | &Stmt::ExprList(ref xs) => self.compile_expr_list(xs, into),
    | &Stmt::Break(ref xs) => {
      match self.loops.kind {
      | LoopKind::TopLevel => {
        // error, break is not inside loop
        let _ = self.out.emit(Inst::Fail);
      }
      | LoopKind::NonTail { .. } => {
        let n = self.compile_expr_list(xs, IntoPointList);
        let &mut LoopKind::NonTail { ref mut break_count, .. } = &mut self.loops.kind else {
          unreachable!()
        };
        for p in self.stack.point.pop_list(n) {
          self.loops.break_stack.push(p);
          *break_count += 1;
        }
      }
      | LoopKind::Tail { .. } => {
        self.compile_expr_list_tail(xs);
      }
      }
      self.yield_point_list(0, into)
    }
    | &Stmt::Continue => {
      match self.loops.kind {
      | LoopKind::TopLevel => {
        // error, break is not inside loop
        let _ = self.out.emit(Inst::Fail);
      }
      | LoopKind::NonTail { head, .. } | LoopKind::Tail { head } => {
        let _ = self.out.emit(Inst::Jump(head.instp));
      }
      }
      self.yield_point_list(0, into)
    }
    | &Stmt::Let(ref ss, ref xs) => {
      let n = ss.len();
      self.compile_expr_list(xs, IntoTuple(n));
      // NB: we bind from left to right, so later bindings shadow earlier
      // ones.
      for (s, x) in ss.iter().zip(self.stack.value.pop_list(n)) {
        if let Some(s) = s.name {
          self.scope.bind(s, Referent::Value(x));
        }
      }
      self.yield_tuple(0, into)
    }
    | &Stmt::Ret(ref xs) => {
      self.compile_expr_list_tail(xs);
      self.yield_point_list(0, into)
    }
    | &Stmt::SetLocal(s, ref x) => {
      let x = self.compile_expr(x, IntoValue);
      if let Some(&Referent::Local(v)) = self.scope.lookup(s) {
        let _ = self.out.emit(Inst::SetLocal(v, x));
        self.yield_tuple(0, into)
      } else {
        // error, symbol does not refer to local variable
        let _ = self.out.emit(Inst::Fail);
        self.yield_point_list(0, into)
      }
    }
    | &Stmt::SetLocalCompound(s, op, ref x) => {
      let x = self.compile_expr(x, IntoValue);
      if let Some(&Referent::Local(v)) = self.scope.lookup(s) {
        let y = self.out.emit(Inst::GetLocal(v));
        let z = self.out.emit_op2(op, y, x);
        let _ = self.out.emit(Inst::SetLocal(v, z));
        self.yield_tuple(0, into)
      } else {
        // error, symbol does not refer to local variable
        let _ = self.out.emit(Inst::Fail);
        self.yield_point_list(0, into)
      }
    }
    | &Stmt::SetField(ref x, s, ref y) => {
      let y = self.compile_expr(y, IntoValue);
      let x = self.compile_expr(x, IntoValue);
      let _ = self.out.emit(Inst::SetField(x, s, y));
      self.yield_tuple(0, into)
    }
    | &Stmt::SetIndex(ref x, ref y, ref z) => {
      let y = self.compile_expr(y, IntoValue);
      let z = self.compile_expr(z, IntoValue);
      let x = self.compile_expr(x, IntoValue);
      let _ = self.out.emit(Inst::SetIndex(x, y, z));
      self.yield_tuple(0, into)
    }
    | &Stmt::DefLocal(s, ref x) => {
      let x = self.compile_expr(x, IntoValue);
      let v = self.out.emit(Inst::DefLocal(x));
      if let Some(s) = s {
        self.scope.bind(s, Referent::Local(v));
      }
      self.yield_tuple(0, into)
    }
    | &Stmt::While(ref x, ref ys) => {
      let p = self.out.emit_jump(0);
      let a = self.out.emit_succ(p, 0);
      let x = self.compile_expr(x, IntoValue);
      let q = self.out.emit_cond(x);
      self.stack.point.push(q.0);
      let _ = self.out.emit_succ(q.1, 0);
      self.loops.enter(a);
      self.scope.enter();
      self.compile_block(ys, IntoBackEdge(a));
      self.scope.leave();
      let n = self.loops.leave(&mut self.stack.point);
      self.yield_point_list(1 + n, into)
    }
    }
  }

  fn compile_stmt_tail(&mut self, stmt: &Stmt) {
    match stmt {
    | &Stmt::ExprList(ref xs) => {
      self.compile_expr_list_tail(xs);
    }
    | &Stmt::While(ref x, ref ys) => {
      let p = self.out.emit_jump(0);
      let a = self.out.emit_succ(p, 0);
      let x = self.compile_expr(x, IntoValue);
      let q = self.out.emit_cond(x);
      let _ = self.out.emit_succ(q.0, 0);
      let _ = self.out.emit(Inst::Ret);
      let _ = self.out.emit_succ(q.1, 0);
      self.loops.enter_tail(a);
      self.scope.enter();
      self.compile_block(ys, IntoBackEdge(a));
      self.scope.leave();
      self.loops.leave_tail();
    }
    | &Stmt::Break(..) | &Stmt::Continue | &Stmt::Ret(..) => {
      let n = self.compile_stmt(stmt, IntoPointList);
      assert!(n == 0);
    }
    | &Stmt::Let(..)
    | &Stmt::DefLocal(..)
    | &Stmt::SetLocal(..)
    | &Stmt::SetLocalCompound(..)
    | &Stmt::SetField(..)
    | &Stmt::SetIndex(..) => {
      self.compile_stmt(stmt, IntoTuple(0));
      let _ = self.out.emit(Inst::Ret);
    }
    }
  }

  fn compile_expr_list<I: IntoWhat>(&mut self, xs: &[Expr], into: I) -> I::What {
    if let [ref x] = *xs {
      self.compile_expr(x, into)
    } else {
      for x in xs.iter() {
        let x = self.compile_expr(x, IntoValue);
        self.stack.value.push(x);
      }
      self.yield_tuple(xs.len(), into)
    }
  }

  fn compile_expr_list_tail(&mut self, xs: &[Expr]) {
    if let [ref x] = *xs {
      self.compile_expr_tail(x);
    } else {
      for x in xs.iter() {
        let x = self.compile_expr(x, IntoValue);
        self.stack.value.push(x);
      }
      self.out.emit_puts(self.stack.value.pop_list(xs.len()));
      let _ = self.out.emit(Inst::Ret);
    }
  }

  fn compile_block<I: IntoWhat>(&mut self, stmt_list: &[Stmt], into: I) -> I::What {
    match stmt_list.split_last() {
    | None => self.yield_tuple(0, into),
    | Some((y, xs)) => {
      self.scope.enter();
      for x in xs {
        self.compile_stmt(x, IntoNil);
      }
      let y = self.compile_stmt(y, into);
      self.scope.leave();
      y
    }
    }
  }

  fn compile_block_tail(&mut self, stmt_list: &[Stmt]) {
    match stmt_list.split_last() {
    | None => {
      let _ = self.out.emit(Inst::Ret);
    }
    | Some((y, xs)) => {
      self.scope.enter();
      for x in xs {
        self.compile_stmt(x, IntoNil);
      }
      self.compile_stmt_tail(y);
      self.scope.leave();
    }
    }
  }
}
