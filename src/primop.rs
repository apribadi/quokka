use crate::type_::TypeAtom::Bool;
use crate::type_::TypeAtom::Int64;
use crate::type_::TypeAtom::Float64;
use crate::type_::TypeAtom;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PrimOp1 {
  BitNotInt64,
  NegFloat64,
  NegInt64,
  Not,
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

impl std::fmt::Display for PrimOp1 {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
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

impl std::fmt::Display for PrimOp2 {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}
