use crate::symbol::Symbol;

#[derive(Debug)]
pub struct Module {
  pub items: Box<[Item]>,
}

#[derive(Debug)]
pub enum Item {
  Fun(Box<Fun>),
}

#[derive(Debug)]
pub struct Fun {
  pub name: Option<Symbol>,
  pub args: Box<[Bind]>,
  pub body: Box<[Stmt]>,
}

#[derive(Debug)]
pub enum Stmt {
  ExprList(Box<[Expr]>),               // a, b
  Let(Box<[Bind]>, Box<[Expr]>),       // let x, y = a, b
  DefLocal(Option<Symbol>, Expr),      // let mutable x = a
  SetLocal(Symbol, Expr),              // x = 1
  SetField(Expr, Symbol, Expr),        // a.foo = 1
  SetIndex(Expr, Expr, Expr),          // a[b] = c
  SetLocalCompound(Symbol, Op2, Expr), // x += a
  Break(Box<[Expr]>),                  // break a, b
  While(Expr, Box<[Stmt]>),            // while (a) { ... }
  Continue,                            // continue
  Ret(Box<[Expr]>),                    // return a, b
}

#[derive(Debug)]
pub enum Expr {
  LiteralBool(bool),                   // true OR false
  LiteralFloat64(f64),                 // 2.0
  LiteralInt64(i64),                   // 3
  GetField(Box<(Expr, Symbol)>),       // a.foo
  GetIndex(Box<(Expr, Expr)>),         // a[b]
  If(Box<(IfCond, Box<[IfCond]>, Option<Box<[Stmt]>>)>),
  Cmp(Box<(Cmp, Expr, Expr)>),         // a != b
  Not(Box<Expr>),                      // ! a
  Op1(Box<(Op1, Expr)>),               // - a
  Op2(Box<(Op2, Expr, Expr)>),         // a + b
  ShortCircuitAnd(Box<(Expr, Expr)>),  // a && b
  ShortCircuitOr(Box<(Expr, Expr)>),   // a || b
  Variable(Symbol),                    // x
  Call(Box<(Expr, Box<[Expr]>)>),      // a(b, c)
  Loop(Box<[Stmt]>),                   // loop { ... }
  Fail,
}

#[derive(Debug)]
pub struct IfCond(pub Expr, pub Box<[Stmt]>);

// TODO: add optional type ascription

#[derive(Debug)]
pub struct Bind {
  pub name: Option<Symbol>,
}

#[derive(Clone, Copy, Debug)]
pub enum Cmp {
  Eq, // a == b
  Ge, // a >= b
  Gt, // a > b
  Le, // a <= b
  Lt, // a < b
  Ne, // a != b
}

#[derive(Clone, Copy, Debug)]
pub enum Op1 {
  BitNot, // ^ a
  Neg,    // - a
}

#[derive(Clone, Copy, Debug)]
pub enum Op2 {
  Add,    // a + b
  BitAnd, // a & b
  BitOr,  // a | b
  BitXor, // a ^ b
  Div,    // a / b
  Mul,    // a * b
  Rem,    // a % b
  Shl,    // a << b
  Shr,    // a >> b
  Sub,    // a - b
}
