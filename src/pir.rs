//! polymorphic intermediate represetnation

use crate::prelude::*;
use crate::symbol::Symbol;
use crate::type_::Type;
use crate::type_::TypeAtom::Bool;
use crate::type_::TypeAtom::Float64;
use crate::type_::TypeAtom::Int64;
use crate::type_::TypeAtom;
use crate::type_::TypeScheme;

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
  pub type_scheme: TypeScheme,
}

pub enum Inst {
  Label(Box<[Type]>, Box<[Type]>),
  Pop(Index, Type),
  Put(Index, Value),
  Instantiate(Symbol, Type),
  ConstBool(bool, Type),
  ConstFloat64(f64, Type),
  ConstInt64(i64, Type),
  DefLocal(Value, Type),
  GetLocal(Local, Type),
  SetLocal(Local, Value),
  GetField(Value, Symbol, Type),
  SetField(Value, Symbol, Value),
  Call(Value, Label),
  Cond(Value, Label, Label),
  GetIndex(Value, Value, Type),
  Jump(Label),
  Not(Value, Type),
  PrimOp1(PrimOp1, Value, Type),
  PrimOp2(PrimOp2, Value, Value, Type),
  SetIndex(Value, Value, Value),
  TailCall(Value),
  Ret,
  Fail,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PrimOp1 {
  BitNotInt64,
  NegFloat64,
  NegInt64,
  Not,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PrimOp2 {
  AddFloat64,
  AddInt64,
  BitAndInt64,
  BitOrInt64,
  BitXorInt64,
  CmpEqFloat64,
  CmpEqInt64,
  CmpLeFloat64,
  CmpLeInt64,
  CmpLtFloat64,
  CmpLtInt64,
  DivFloat64,
  DivInt64,
  MulFloat64,
  MulInt64,
  RemInt64,
  ShlInt64,
  ShrInt64,
  SubFloat64,
  SubInt64,
}

impl Display for Inst {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
    | &Self::Label(ref a, ref b) =>
      write!(f, "label [{}] [{}]", CommaSeparatedList(a), CommaSeparatedList(b)),
    | &Self::Pop(i, ref t) =>
      write!(f, "= pop {} : {}", i, t),
    | &Self::Put(i, x) =>
      write!(f, "put {} %{}", i, x),
    | &Self::Instantiate(s, ref t) =>
      write!(f, "= instantiate «{}» : {}", s, t),
    | &Self::ConstBool(p, ref t) =>
      write!(f, "= const.bool {} : {}", p, t),
    | &Self::ConstFloat64(n, ref t) =>
      write!(f, "= const.float64 {} : {}", n, t),
    | &Self::ConstInt64(n, ref t) =>
      write!(f, "= const.int64 {} : {}", n, t),
    | &Self::DefLocal(x, ref t) =>
      write!(f, "= def-local %{} : Local {}", x, t),
    | &Self::GetLocal(v, ref t) =>
      write!(f, "= [ %{} ] : {}", v, t),
    | &Self::SetLocal(v, x) =>
      write!(f, "[ %{} ] <- %{}", v, x),
    | &Self::GetField(x, s, ref t) =>
      write!(f, "= %{} [ .{} ] : {}", x, s, t),
    | &Self::SetField(x, s, y) =>
      write!(f, "%{} [ .{} ] <- %{}", x, s, y),
    | &Self::GetIndex(x, y, ref t) =>
      write!(f, "= %{} [ %{} ] : {}", x, y, t),
    | &Self::SetIndex(x, y, z) =>
      write!(f, "%{} [ %{} ] <- %{}", x, y, z),
    | &Self::Not(x, ref t) =>
      write!(f, "= not %{} : {}", x, t),
    | &Self::PrimOp1(op, x, ref t) =>
      write!(f, "= {} %{} : {}", op, x, t),
    | &Self::PrimOp2(op, x, y, ref t) =>
      write!(f, "= {} %{} %{} : {}", op, x, y, t),
    | &Self::Jump(a) =>
      write!(f, "jump ==> %{}", a),
    | &Self::Cond(x, a, b) =>
      write!(f, "cond %{} ==> %{} %{}", x, a, b),
    | &Self::Call(x, a) =>
      write!(f, "call %{} ==> %{}", x, a),
    | &Self::TailCall(x) =>
      write!(f, "tail-call %{}", x),
    | &Self::Ret =>
      write!(f, "ret"),
    | &Self::Fail =>
      write!(f, "==> fail"),
    }
  }
}

static OP1_TABLE: [(&'static str, TypeAtom, TypeAtom); 4] = [
  ("bitnot.int64", Int64, Int64),
  ("neg.float64", Float64, Float64),
  ("neg.int64", Int64, Int64),
  ("not", Bool, Bool),
];

impl PrimOp1 {
  pub fn as_str(&self) -> &'static str {
    OP1_TABLE[*self as usize].0
  }

  pub fn arg_type(&self) -> TypeAtom {
    OP1_TABLE[*self as usize].1
  }

  pub fn out_type(&self) -> TypeAtom {
    OP1_TABLE[*self as usize].2
  }
}

impl Display for PrimOp1 {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

static OP2_TABLE: [(&'static str, (TypeAtom, TypeAtom), TypeAtom); 20] = [
  ("add.float64", (Float64, Float64), Float64),
  ("add.int64", (Int64, Int64), Int64),
  ("bitand.int64", (Int64, Int64), Int64),
  ("bitor.int64", (Int64, Int64), Int64),
  ("bitxor.int64", (Int64, Int64), Int64),
  ("cmpeq.float64", (Float64, Float64), Bool),
  ("cmpeq.int64", (Int64, Int64), Bool),
  ("cmple.float64", (Float64, Float64), Bool),
  ("cmple.int64", (Int64, Int64), Bool),
  ("cmplt.float64", (Float64, Float64), Bool),
  ("cmplt.int64", (Int64, Int64), Bool),
  ("div.float64", (Float64, Float64), Float64),
  ("div.int64", (Int64, Int64), Int64),
  ("mul.float64", (Float64, Float64), Float64),
  ("mul.int64", (Int64, Int64), Int64),
  ("rem.int64", (Int64, Int64), Int64),
  ("shl.int64", (Int64, Int64), Int64),
  ("shr.int64", (Int64, Int64), Int64),
  ("sub.float64", (Float64, Float64), Float64),
  ("sub.int64", (Int64, Int64), Int64),
];

impl PrimOp2 {
  pub fn as_str(&self) -> &'static str {
    OP2_TABLE[*self as usize].0
  }

  pub fn arg_type(&self) -> (TypeAtom, TypeAtom) {
    OP2_TABLE[*self as usize].1
  }

  pub fn out_type(&self) -> TypeAtom {
    OP2_TABLE[*self as usize].2
  }
}

impl Display for PrimOp2 {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

