//! polymorphic intermediate represetnation

use crate::prelude::*;
use crate::primop::PrimOp1;
use crate::primop::PrimOp2;
use crate::symbol::Symbol;
use crate::type_::Type;

type Index = usize;
type Label = usize;
type Local = usize;
type Value = usize;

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
      write!(f, "= const-bool {} : {}", p, t),
    | &Self::ConstFloat64(n, ref t) =>
      write!(f, "= const-float64 {} : {}", n, t),
    | &Self::ConstInt64(n, ref t) =>
      write!(f, "= const-int64 {} : {}", n, t),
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
