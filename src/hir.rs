//! untyped linear intermediate represenation

use crate::symbol::Symbol;

type Arity = usize;
type Index = usize;
type Label = usize;
type Local = usize;
type Value = usize;

pub struct Module {
  pub funs: Box<[FunDef]>,
  pub code: Box<[Inst]>,
}

pub struct FunDef {
  pub name: Option<Symbol>,
  pub pos: usize,
  pub len: usize,
}

#[derive(Clone, Copy)]
pub enum Inst {
  Label(Arity, Arity),
  Pop(Index),
  Put(Index, Value),
  Instantiate(Symbol),
  ConstBool(bool),
  ConstFloat64(f64),
  ConstInt64(i64),
  DefLocal(Value),
  GetLocal(Local),
  SetLocal(Local, Value),
  GetField(Value, Symbol),
  SetField(Value, Symbol, Value),
  GetIndex(Value, Value),
  SetIndex(Value, Value, Value),
  Cmp(Cmp, Value, Value),
  Not(Value),
  Op1(Op1, Value),
  Op2(Op2, Value, Value),
  Jump(Label),
  Cond(Value, Label, Label),
  Call(Value, Label),
  TailCall(Value),
  Ret,
  Fail,
}

// NB:
//
// we normalize some comparison operators
// - x != y => not (x == y)
// - x >= y => y <= x
// - x > y => y < x

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cmp {
  Eq,
  Le,
  Lt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op1 {
  BitNot,
  Neg,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op2 {
  Add,
  BitAnd,
  BitOr,
  BitXor,
  Div,
  Mul,
  Rem,
  Shl,
  Shr,
  Sub,
}

impl std::fmt::Display for Cmp {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | Self::Eq => write!(f, "=="),
    | Self::Le => write!(f, "<="),
    | Self::Lt => write!(f, "<"),
    }
  }
}

impl std::fmt::Display for Op1 {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | Self::BitNot => write!(f, "^"),
    | Self::Neg => write!(f, "-"),
    }
  }
}

impl std::fmt::Display for Op2 {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | Self::Add => write!(f, "+"),
    | Self::BitAnd => write!(f, "&"),
    | Self::BitOr => write!(f, "|"),
    | Self::BitXor => write!(f, "^"),
    | Self::Div => write!(f, "/"),
    | Self::Mul => write!(f, "*"),
    | Self::Rem => write!(f, "%"),
    | Self::Shl => write!(f, "<<"),
    | Self::Shr => write!(f, ">>"),
    | Self::Sub => write!(f, "-"),
    }
  }
}

impl std::fmt::Display for Inst {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | Self::Label(n, k) => write!(f, "label {} {}", n, k),
    | Self::Pop(i) => write!(f, "= pop {}", i),
    | Self::Put(i, x) => write!(f, "put {} %{}", i, x),
    | Self::Instantiate(s) => write!(f, "= instantiate «{}»", s),
    | Self::ConstBool(p) => write!(f, "= const.bool {}", p),
    | Self::ConstFloat64(n) => write!(f, "= const.float64 {}", n),
    | Self::ConstInt64(n) => write!(f, "= const.int64 {}", n),
    | Self::DefLocal(x) => write!(f, "= def-local %{}", x),
    | Self::GetLocal(v) => write!(f, "= [ %{} ]", v),
    | Self::SetLocal(v, x) => write!(f, "[ %{} ] <- %{}", v, x),
    | Self::GetField(x, s) => write!(f, "= %{} [ .{} ]", x, s),
    | Self::SetField(x, s, y) => write!(f, "%{} [ .{} ] <- %{}", x, s, y),
    | Self::GetIndex(x, y) => write!(f, "= %{} [ %{} ]", x, y),
    | Self::SetIndex(x, y, z) => write!(f, "%{} [ %{} ] <- %{}", x, y, z),
    | Self::Cmp(op, x, y) => write!(f, "= %{} {} %{}", x, op, y),
    | Self::Not(x) => write!(f, "= not %{}", x),
    | Self::Op1(op, x) => write!(f, "= {} %{}", op, x),
    | Self::Op2(op, x, y) => write!(f, "= %{} {} %{}", x, op, y),
    | Self::Jump(a) => write!(f, "jump ==> %{}", a),
    | Self::Cond(x, a, b) => write!(f, "cond %{} ==> %{} %{}", x, a, b),
    | Self::Call(x, a) => write!(f, "call %{} ==> %{}", x, a),
    | Self::TailCall(x) => write!(f, "tail-call %{}", x),
    | Self::Ret => write!(f, "ret"),
    | Self::Fail => write!(f, "==> fail"),
    }
  }
}

impl Inst {
  pub fn remap(&self, f: impl Fn(usize) -> usize) -> Self {
    match self {
    | &Self::Label(m, n) => Self::Label(m, n),
    | &Self::Pop(i) => Self::Pop(i),
    | &Self::Put(i, x) => Self::Put(i, f(x)),
    | &Self::Instantiate(s) => Self::Instantiate(s),
    | &Self::ConstBool(u) => Self::ConstBool(u),
    | &Self::ConstFloat64(u) => Self::ConstFloat64(u),
    | &Self::ConstInt64(u) => Self::ConstInt64(u),
    | &Self::DefLocal(v) => Self::DefLocal(f(v)),
    | &Self::GetLocal(v) => Self::GetLocal(f(v)),
    | &Self::SetLocal(v, x) => Self::SetLocal(f(v), f(x)),
    | &Self::GetField(x, s) => Self::GetField(f(x), s),
    | &Self::SetField(x, s, y) => Self::SetField(f(x), s, f(y)),
    | &Self::GetIndex(x, y) => Self::GetIndex(f(x), f(y)),
    | &Self::SetIndex(x, y, z) => Self::SetIndex(f(x), f(y), f(z)),
    | &Self::Cmp(op, x, y) => Self::Cmp(op, f(x), f(y)),
    | &Self::Not(x) => Self::Not(f(x)),
    | &Self::Op1(op, x) => Self::Op1(op, f(x)),
    | &Self::Op2(op, x, y) => Self::Op2(op, f(x), f(y)),
    | &Self::Jump(a) => Self::Jump(f(a)),
    | &Self::Cond(x, a, b) => Self::Cond(f(x), f(a), f(b)),
    | &Self::Call(x, a) => Self::Call(f(x), f(a)),
    | &Self::TailCall(x) => Self::TailCall(f(x)),
    | &Self::Ret => Self::Ret,
    | &Self::Fail => Self::Fail,
    }
  }

  pub fn is_terminal(&self) -> bool {
    match self {
    | &Self::Jump(..)
    | &Self::Cond(..)
    | &Self::Call(..)
    | &Self::TailCall(..)
    | &Self::Ret
    | &Self::Fail => true,
    | _ => false,
    }
  }
}

struct IterBlockInsts<'a> {
  code: &'a [Inst],
  start: usize,
  index: usize,
}

pub fn iter_block_insts<'a>(
    code: &'a [Inst],
    index: usize,
  ) -> impl Iterator<Item = (usize, &'a Inst)>
{
  IterBlockInsts {
    code,
    start: index,
    index,
  }
}

impl<'a> Iterator for IterBlockInsts<'a> {
  type Item = (usize, &'a Inst);

  fn next(&mut self) -> Option<Self::Item> {
    let i = self.index;
    if i != self.start {
      if i < self.code.len() {
        if let Inst::Label(..) = self.code[i] {
          return None;
        }
      } else {
        return None;
      }
    }
    self.index += 1;
    Some((i, &self.code[i]))
  }
}
