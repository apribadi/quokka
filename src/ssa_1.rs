#[derive(Clone, Copy, Debug)]
pub enum PrimOp1 {
  BitNotI64,
  NegI64,
  Not,
}

#[derive(Clone, Copy, Debug)]
pub enum PrimOp2 {
  AddI64,
  BitAndI64,
  BitOrI64,
  BitXorI64,
  CmpEqI64,
  CmpGeI64,
  CmpGtI64,
  CmpLeI64,
  CmpLtI64,
  CmpNeI64,
  DivI64,
  MulI64,
  RemI64,
  ShlI64,
  ShrI64,
  SubI64,
}
