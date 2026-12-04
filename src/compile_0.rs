//! lowering pass
//!
//! abstract syntax tree -> linearized bytecode + item references

use crate::ast;
use crate::ast::Expr;
use crate::ast::Stmt;
use crate::ast::Cond;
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
    ctx.compile_block(&f.body, IntoTail);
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

const DUMMY: usize = usize::MAX;

#[derive(Clone, Copy)]
enum Referent {
  Local(Local),
  Value(Value),
}

#[derive(Clone, Copy)]
struct Point {
  inst: usize,
  kind: PointKind,
}

#[derive(Clone, Copy)]
enum PointKind {
  Jump { arity: usize },
  Cond { which: bool },
  Call,
}

#[derive(Clone, Copy)]
struct Label {
  inst: usize,
  arity: usize,
}

struct LoopInfo {
  head: Label,
  break_count: usize,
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
  cond0: Vec<Point>,
  cond1: Vec<Point>,
}

struct LoopsCtx {
  stack: Vec<LoopInfo>,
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
  code: Vec<Inst>,
}

impl LoopsCtx {
  fn enter(&mut self, head: Label) {
    self.stack.push(LoopInfo { head, break_count: 0 });
  }

  fn leave(&mut self, point_stack: &mut Vec<Point>) -> usize {
    let n = self.stack.pop().unwrap().break_count;
    for p in self.break_stack.pop_list(n) {
      point_stack.push(p);
    }
    n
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
        let _ = self.table.insert(s, x);
      } else {
        let _ = self.table.remove(&s);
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

  fn emit_label(&mut self, arity: usize) -> Label {
    let i = self.emit(Inst::Label(arity, 0));
    self.block_label = i;
    Label { inst: i, arity }
  }

  fn emit_call(&mut self, value: usize) -> Point {
    Point {
      inst: self.emit(Inst::Call(value, DUMMY)),
      kind: PointKind::Call,
    }
  }

  fn emit_jump(&mut self, arity: usize) -> Point {
    Point {
      inst: self.emit(Inst::Jump(DUMMY)),
      kind: PointKind::Jump { arity }
    }
  }

  fn emit_cond(&mut self, value: usize) -> (Point, Point) {
    let i = self.emit(Inst::Cond(value, DUMMY, DUMMY));
    ( Point {
        inst: i,
        kind: PointKind::Cond { which: false }, },
      Point {
        inst: i,
        kind: PointKind::Cond { which: true }, }, )
  }

  fn emit_succ(&mut self, arity: usize, point: Point) -> Label {
    let a = self.emit_label(arity);
    self.patch(point, a);
    a
  }

  fn emit_join(&mut self, arity: usize, stack: &mut Vec<Point>, count: usize) -> Label {
    let a = self.emit_label(arity);
    for p in stack.pop_list(count) {
      self.patch(p, a); }
    a
  }

  fn emit_pop1(&mut self) -> Value {
    self.emit(Inst::Pop(0))
  }

  fn emit_pops(&mut self, arity: usize, stack: &mut Vec<Value>) {
    for i in 0 .. arity {
      stack.push(self.emit(Inst::Pop(i)));
    }
  }

  fn emit_put1(&mut self, value: Value) {
    let Inst::Label(_, 0) = self.code[self.block_label] else { unreachable!() };
    let _ = self.emit(Inst::Put(0, value));
    let Inst::Label(_, ref mut n) = self.code[self.block_label] else { unreachable!() };
    *n = 1;
    self.block_label = DUMMY;
  }

  fn emit_puts(&mut self, values: impl IntoIterator<Item = Value>) {
    let Inst::Label(_, 0) = self.code[self.block_label] else { unreachable!() };
    let mut i = 0;
    for x in values {
      let _ = self.emit(Inst::Put(i, x));
      i += 1;
    }
    let Inst::Label(_, ref mut n) = self.code[self.block_label] else { unreachable!() };
    *n = i;
    self.block_label = DUMMY;
  }

  fn patch(&mut self, p: Point, a: Label) {
    match (&mut self.code[p.inst], p.kind) {
    | (&mut Inst::Jump(ref mut point), PointKind::Jump { arity }) if a.arity == arity => {
      *point = a.inst;
    }
    | (&mut Inst::Cond(_, ref mut point, _), PointKind::Cond { which: false }) if a.arity == 0 => {
      *point = a.inst;
    }
    | (&mut Inst::Cond(_, _, ref mut point), PointKind::Cond { which: true }) if a.arity == 0 => {
      *point = a.inst;
    }
    | (&mut Inst::Call(_, ref mut point), PointKind::Call) => {
      *point = a.inst;
    }
    | (_, _) => {
      self.code[p.inst] = Inst::Fail;
    }
    }
  }

  fn patch_fail(&mut self, p: Point) {
    self.code[p.inst] = Inst::Fail;
  }

  fn patch_tail(&mut self, p: Point) {
    let next_inst = self.code.len();
    match (&mut self.code[p.inst], p.kind) {
    | (&mut Inst::Jump(..), PointKind::Jump { .. }) => {
      self.code[p.inst] = Inst::Ret;
    }
    | (&mut Inst::Cond(_, ref mut point, _), PointKind::Cond { which: false }) => {
      *point = next_inst;
      let _ = self.emit_label(0);
      let _ = self.emit(Inst::Ret);
    }
    | (&mut Inst::Cond(_, _, ref mut point), PointKind::Cond { which: true }) => {
      *point = next_inst;
      let _ = self.emit_label(0);
      let _ = self.emit(Inst::Ret);
    }
    | (&mut Inst::Call(f, _), PointKind::Call) => {
      self.code[p.inst] = Inst::TailCall(f);
    }
    | (_, _) => {
      self.code[p.inst] = Inst::Fail;
    }
    }
  }
}

trait IntoWhat: Sized {
  type What;

  fn yield_value(_: &mut Ctx, _: Value, _: Self) -> Self::What;

  fn yield_tuple(_: &mut Ctx, _: usize, _: Self) -> Self::What;

  fn yield_point(_: &mut Ctx, _: usize, _: Self) -> Self::What;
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
      ctx.out.emit_pop1()
    }
  }

  fn yield_point(ctx: &mut Ctx, count: usize, _: Self) -> Self::What {
    let _ = ctx.out.emit_join(1, &mut ctx.stack.point, count);
    ctx.out.emit_pop1()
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
      ctx.out.emit_pops(into.0, &mut ctx.stack.value);
    }
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, into: Self) -> Self::What {
    if into.0 != arity {
      // error, arity mismatch
      let _ = ctx.stack.value.pop_list(arity);
      let _ = ctx.out.emit(Inst::Fail);
      let _ = ctx.out.emit_label(into.0);
      ctx.out.emit_pops(into.0, &mut ctx.stack.value);
    }
  }

  fn yield_point(ctx: &mut Ctx, count: usize, into: Self) -> Self::What {
    let _ = ctx.out.emit_join(into.0, &mut ctx.stack.point, count);
    ctx.out.emit_pops(into.0, &mut ctx.stack.value);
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

  fn yield_point(ctx: &mut Ctx, count: usize, _: Self) -> Self::What {
    let _ = ctx.out.emit_join(0, &mut ctx.stack.point, count);
  }
}

struct IntoPoint;

impl IntoWhat for IntoPoint {
  type What = usize;

  fn yield_value(ctx: &mut Ctx, value: Value, _: Self) -> Self::What {
    ctx.out.emit_put1(value);
    ctx.stack.point.push(ctx.out.emit_jump(1));
    1
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    ctx.out.emit_puts(ctx.stack.value.pop_list(arity));
    ctx.stack.point.push(ctx.out.emit_jump(arity));
    1
  }

  fn yield_point(_: &mut Ctx, count: usize, _: Self) -> Self::What {
    count
  }
}

struct IntoTail;

impl IntoWhat for IntoTail {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, _: Self) -> Self::What {
    ctx.out.emit_put1(value);
    let _ = ctx.out.emit(Inst::Ret);
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, _: Self) -> Self::What {
    ctx.out.emit_puts(ctx.stack.value.pop_list(arity));
    let _ = ctx.out.emit(Inst::Ret);
  }

  fn yield_point(ctx: &mut Ctx, count: usize, _: Self) -> Self::What {
    for p in ctx.stack.point.pop_list(count) {
      ctx.out.patch_tail(p);
    }
  }
}

struct IntoBack(Label);

impl IntoWhat for IntoBack {
  type What = ();

  fn yield_value(ctx: &mut Ctx, value: Value, into: Self) -> Self::What {
    ctx.out.emit_put1(value);
    let p = ctx.out.emit_jump(1);
    ctx.out.patch(p, into.0);
  }

  fn yield_tuple(ctx: &mut Ctx, arity: usize, into: Self) -> Self::What {
    ctx.out.emit_puts(ctx.stack.value.pop_list(arity));
    let p = ctx.out.emit_jump(arity);
    ctx.out.patch(p, into.0);
  }

  fn yield_point(ctx: &mut Ctx, count: usize, into: Self) -> Self::What {
    for p in ctx.stack.point.pop_list(count) {
      ctx.out.patch(p, into.0)
    }
  }
}

fn compile_cmp(op: ast::Cmp) ->
  ( ssa::Cmp
  , bool // flip arg
  , bool // flip out
  )
{
  match op {
  | ast::Cmp::Eq => (ssa::Cmp::Eq, false, false),
  | ast::Cmp::Le => (ssa::Cmp::Le, false, false),
  | ast::Cmp::Lt => (ssa::Cmp::Lt, false, false),
  | ast::Cmp::Ne => (ssa::Cmp::Eq, false, true),
  | ast::Cmp::Ge => (ssa::Cmp::Le, true, false),
  | ast::Cmp::Gt => (ssa::Cmp::Lt, true, false),
  }
}

fn compile_op1(op: ast::Op1) -> ssa::Op1 {
  match op {
  | ast::Op1::BitNot => ssa::Op1::BitNot,
  | ast::Op1::Neg => ssa::Op1::Neg,
  }
}

fn compile_op2(op: ast::Op2) -> ssa::Op2 {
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
  }
}

impl Ctx {
  fn new() -> Self {
    Self {
      stack: StackCtx {
        value: Vec::new(),
        point: Vec::new(),
        cond0: Vec::new(),
        cond1: Vec::new(),
      },
      loops: LoopsCtx {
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
        block_label: DUMMY,
        funs: Vec::new(),
        code: Vec::new(),
      },
    }
  }

  fn yield_value<I: IntoWhat>(&mut self, x: Value, into: I) -> I::What {
    I::yield_value(self, x, into)
  }

  fn yield_tuple<I: IntoWhat>(&mut self, arity: usize, into: I) -> I::What {
    I::yield_tuple(self, arity, into)
  }

  fn yield_point<I: IntoWhat>(&mut self, count: usize, into: I) -> I::What {
    I::yield_point(self, count, into)
  }

  fn compile_expr<I: IntoWhat>(&mut self, expr: &Expr, into: I) -> I::What {
    match expr {
    | &Expr::Call(ref e) => {
      let (ref f, ref x) = **e;
      for x in x.iter() {
        let x = self.compile_expr(x, IntoValue);
        self.stack.value.push(x);
      }
      let f = self.compile_expr(f, IntoValue); // NB: evaluated *after* args
      self.out.emit_puts(self.stack.value.pop_list(x.len()));
      self.stack.point.push(self.out.emit_call(f));
      self.yield_point(1, into)
    }
    | &Expr::Fail => {
      let _ = self.out.emit(Inst::Fail);
      self.yield_point(0, into)
    }
    | &Expr::If(ref e) => {
      let (ref x, ref y, ref z) = **e;
      let mut m;
      let mut n = 0;
      {
        let Cond(p, a) = x;
        let p = self.compile_expr_cond(p);
        m = p.0;
        let _ = self.out.emit_join(0, &mut self.stack.cond1, p.1);
        n += self.compile_block(a, IntoPoint);
      }
      for Cond(p, a) in y.iter() {
        let _ = self.out.emit_join(0, &mut self.stack.cond0, m);
        let p = self.compile_expr_cond(p);
        m = p.0;
        let _ = self.out.emit_join(0, &mut self.stack.cond1, p.1);
        n += self.compile_block(a, IntoPoint);
      }
      if let Some(a) = z {
        let _ = self.out.emit_join(0, &mut self.stack.cond0, m);
        n += self.compile_block(a, IntoPoint);
      } else {
        self.stack.point.extend(self.stack.cond0.pop_list(m));
        n += m;
      }
      self.yield_point(n, into)
    }
    /*
    | &Expr::If(ref e) => {
      let (ref x, ref ys) = **e;
      let x = self.compile_expr_cond(x);
      self.stack.point.extend(self.stack.cond0.pop_list(x.0)); // false
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1); // true
      let n = self.compile_block(ys, IntoPoint);
      self.yield_point(x.0 + n, into)
    }
    | &Expr::IfElse(ref e) => {
      let (ref x, ref ys, ref zs) = **e;
      let x = self.compile_expr_cond(x);
      let _ = self.out.emit_join(0, &mut self.stack.cond0, x.0); // false
      let m = self.compile_block(zs, IntoPoint);
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1); // true
      let n = self.compile_block(ys, IntoPoint);
      self.yield_point(m + n, into)
    }
    */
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
      let a = self.out.emit_succ(0, p);
      self.loops.enter(a);
      self.scope.enter();
      self.compile_block(xs, IntoBack(a));
      self.scope.leave();
      let n = self.loops.leave(&mut self.stack.point);
      self.yield_point(n, into)
    }
    | &Expr::Cmp(ref e) => {
      let (op, ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.compile_expr(y, IntoValue);
      let (op, flip_arg, flip_out) = compile_cmp(op);
      let (x, y) = if flip_arg { (y, x) } else { (x, y) };
      let z = self.out.emit(Inst::Cmp(op, x, y));
      let z = if flip_out { self.out.emit(Inst::Not(z)) } else { z };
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
      let y = self.out.emit(Inst::Op1(compile_op1(op), x));
      self.yield_value(y, into)
    }
    | &Expr::Op2(ref e) => {
      let (op, ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.compile_expr(y, IntoValue);
      let z = self.out.emit(Inst::Op2(compile_op2(op), x, y));
      self.yield_value(z, into)
    }
    | &Expr::ShortCircuitAnd(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr_cond(x);
      let _ = self.out.emit_join(0, &mut self.stack.cond0, x.0);
      let z = self.out.emit(Inst::ConstBool(false));
      self.out.emit_put1(z);
      self.stack.point.push(self.out.emit_jump(1));
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1);
      let n = self.compile_expr(y, IntoPoint);
      self.yield_point(1 + n, into)
    }
    | &Expr::ShortCircuitOr(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr_cond(x);
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1);
      let z = self.out.emit(Inst::ConstBool(true));
      self.out.emit_put1(z);
      self.stack.point.push(self.out.emit_jump(1));
      let _ = self.out.emit_join(0, &mut self.stack.cond0, x.0);
      let n = self.compile_expr(y, IntoPoint);
      self.yield_point(1 + n, into)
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

  fn compile_expr_cond(&mut self, expr: &Expr) -> (usize, usize) {
    match expr {
    | &Expr::LiteralBool(false) => {
      self.stack.cond0.push(self.out.emit_jump(0));
      (1, 0)
    }
    | &Expr::LiteralBool(true) => {
      self.stack.cond1.push(self.out.emit_jump(0));
      (0, 1)
    }
    | &Expr::Cmp(ref e) => {
      let (op, ref x, ref y) = **e;
      let x = self.compile_expr(x, IntoValue);
      let y = self.compile_expr(y, IntoValue);
      let (op, flip_arg, flip_out) = compile_cmp(op);
      let (x, y) = if flip_arg { (y, x) } else { (x, y) };
      let z = self.out.emit(Inst::Cmp(op, x, y));
      let p = self.out.emit_cond(z);
      if flip_out {
        self.stack.cond0.push(p.1);
        self.stack.cond1.push(p.0);
      } else {
        self.stack.cond0.push(p.0);
        self.stack.cond1.push(p.1);
      }
      (1, 1)
    }
    | &Expr::Not(ref x) => {
      swap(&mut self.stack.cond0, &mut self.stack.cond1);
      let x = self.compile_expr_cond(x);
      swap(&mut self.stack.cond0, &mut self.stack.cond1);
      (x.1, x.0)
    }
    | &Expr::ShortCircuitAnd(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr_cond(x);
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1);
      let y = self.compile_expr_cond(y);
      (x.0 + y.0, y.1)
    }
    | &Expr::ShortCircuitOr(ref e) => {
      let (ref x, ref y) = **e;
      let x = self.compile_expr_cond(x);
      let _ = self.out.emit_join(0, &mut self.stack.cond0, x.0);
      let y = self.compile_expr_cond(y);
      (y.0, x.1 + y.1)
    }
    | x => {
      let x = self.compile_expr(x, IntoValue);
      let p = self.out.emit_cond(x);
      self.stack.cond0.push(p.0);
      self.stack.cond1.push(p.1);
      (1, 1)
    }
    }
  }

  fn compile_stmt<I: IntoWhat>(&mut self, stmt: &Stmt, into: I) -> I::What {
    match stmt {
    | &Stmt::ExprList(ref xs) => {
      self.compile_expr_list(xs, into)
    }
    | &Stmt::Break(ref xs) => {
      let n = self.compile_expr_list(xs, IntoPoint);
      match self.loops.stack.last_mut() {
      | None => {
        // error, break is not inside loop
        for p in self.stack.point.pop_list(n) {
          self.out.patch_fail(p);
        }
      }
      | Some(ref mut info) => {
        for p in self.stack.point.pop_list(n) {
          self.loops.break_stack.push(p);
        }
        info.break_count += n;
      }
      }
      self.yield_point(0, into)
    }
    | &Stmt::Continue => {
      match self.loops.stack.last() {
      | None => {
        // error, continue is not inside loop
        let _ = self.out.emit(Inst::Fail);
      }
      | Some(info) => {
        let _ = self.out.emit(Inst::Jump(info.head.inst));
      }
      }
      self.yield_point(0, into)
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
      self.compile_expr_list(xs, IntoTail);
      self.yield_point(0, into)
    }
    | &Stmt::SetLocal(s, ref x) => {
      let x = self.compile_expr(x, IntoValue);
      if let Some(&Referent::Local(v)) = self.scope.lookup(s) {
        let _ = self.out.emit(Inst::SetLocal(v, x));
        self.yield_tuple(0, into)
      } else {
        // error, symbol does not refer to local variable
        let _ = self.out.emit(Inst::Fail);
        self.yield_point(0, into)
      }
    }
    | &Stmt::SetLocalCompound(s, op, ref x) => {
      let x = self.compile_expr(x, IntoValue);
      if let Some(&Referent::Local(v)) = self.scope.lookup(s) {
        let y = self.out.emit(Inst::GetLocal(v));
        let z = self.out.emit(Inst::Op2(compile_op2(op), y, x));
        let _ = self.out.emit(Inst::SetLocal(v, z));
        self.yield_tuple(0, into)
      } else {
        // error, symbol does not refer to local variable
        let _ = self.out.emit(Inst::Fail);
        self.yield_point(0, into)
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
      let a = self.out.emit_succ(0, p);
      let x = self.compile_expr_cond(x);
      self.stack.point.extend(self.stack.cond0.pop_list(x.0));
      let _ = self.out.emit_join(0, &mut self.stack.cond1, x.1);
      self.loops.enter(a);
      self.scope.enter();
      self.compile_block(ys, IntoBack(a));
      self.scope.leave();
      let n = self.loops.leave(&mut self.stack.point);
      self.yield_point(x.0 + n, into)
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

  fn compile_block<I: IntoWhat>(&mut self, stmt_list: &[Stmt], into: I) -> I::What {
    match stmt_list.split_last() {
    | None => {
      self.yield_tuple(0, into)
    }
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
}
