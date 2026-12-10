use crate::prelude::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TypeAtom {
  Bool,
  F64,
  I64,
}

/*
// V = (v)alue type
// T = (t)uple type
// I = (i)d, type variable
#[derive(Clone, Copy, Debug)]
pub enum TypeHead<V, T, I> {
  Array(V),
  Atom(TypeAtom),
  Fun(T, T),
}

pub struct TypeId(pub usize);
*/

#[derive(Debug)]
pub enum Type {
  Array(Box<Type>),
  Atom(TypeAtom),
  Fun(Box<[Type]>, TypeTuple),
  Var(usize),
}

#[derive(Debug)]
pub enum TypeTuple {
  Tuple(Box<[Type]>),
  Var(usize),
}

pub struct TypeScheme(pub usize, pub Type);

impl TypeAtom {
  pub fn as_str(&self) -> &'static str {
    match self {
      &Self::Bool => "bool",
      &Self::F64 => "f64",
      &Self::I64 => "i64",
    }
  }
}

impl std::fmt::Display for TypeAtom {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

impl std::fmt::Display for Type {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | &Type::Array(ref a) =>
      write!(f, "Array[{}]", a),
    | &Type::Atom(t) =>
      write!(f, "{}", t),
    | &Type::Fun(ref a, ref b) =>
      write!(f, "fun({}) -> {}", CommaSeparatedList(a), b),
    | &Type::Var(n) =>
      write!(f, "'{}", n),
    }
  }
}

impl std::fmt::Display for TypeTuple {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | &TypeTuple::Tuple(ref t) =>
      write!(f, "({})", CommaSeparatedList(t)),
    | &TypeTuple::Var(n) =>
      write!(f, "'{}", n),
    }
  }
}

impl std::fmt::Display for TypeScheme {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if self.0 == 0 {
      write!(f, "{}", self.1)
    } else {
      write!(f, "∀")?;
      for i in 0 .. self.0 { write!(f, " '{}", i)?; }
      write!(f, " . {}", self.1)
    }
  }
}
