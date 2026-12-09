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
    write!(f, "{:?}", self)
  }
}

