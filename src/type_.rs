use crate::prelude::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TypeAtom {
  Bool,
  Float64,
  Int64,
}

#[derive(Debug)]
pub enum Type<T = usize> {
  Array(Box<Type<T>>),
  Atom(TypeAtom),
  Fun(Box<[Type<T>]>, TypeTuple<T>),
  Var(T),
}

impl<T> Type<T> {
  /*
  pub fn map<U>(&self, f: impl Copy + Fn(&T) -> Type<U>) -> Type<U> {
    let Ok(t): Result<_, !> = self.try_map(|u| Ok(f(u)));
    t
  }
  */

  pub fn try_map<U, E>(
      &self,
      f: impl Copy + Fn(&T) -> Result<Type<U>, E>,
      g: impl Copy + Fn(&T) -> Result<TypeTuple<U>, E>,
    ) -> Result<Type<U>, E>
  {
    match self {
    | &Type::Array(ref a) =>
      Ok(Type::Array(Box::new(a.try_map(f, g)?))),
    | &Type::Atom(t) =>
      Ok(Type::Atom(t)),
    | &Type::Fun(ref a, ref b) =>
      Ok(Type::Fun(list::try_map(a, |u| u.try_map(f, g))?, b.try_map(f, g)?)),
    | &Type::Var(ref t) =>
      Ok(f(t)?),
    }
  }
}

#[derive(Debug)]
pub enum TypeTuple<T = usize> {
  Tuple(Box<[Type<T>]>),
  Var(T),
}

impl<T> TypeTuple<T> {
  /*
  pub fn map<U>(&self, f: impl Copy + Fn(&T) -> TypeTuple<U>) -> TypeTuple<U> {
    let Ok(t): Result<_, !> = self.try_map(|u| Ok(f(u)));
    t
  }
  */

  pub fn try_map<U, E>(
      &self,
      f: impl Copy + Fn(&T) -> Result<Type<U>, E>,
      g: impl Copy + Fn(&T) -> Result<TypeTuple<U>, E>,
    ) -> Result<TypeTuple<U>, E>
  {
    match self {
    | &TypeTuple::Tuple(ref a) =>
      Ok(TypeTuple::Tuple(list::try_map(a, |u: &Type<T>| u.try_map(f, g))?)),
    | &TypeTuple::Var(ref t) =>
      Ok(g(t)?),
    }
  }
}

pub struct TypeScheme<T = usize>(pub usize, pub Type<T>);

impl<T> TypeScheme<T> {
  pub fn try_map<U, E>(
      &self,
      f: impl Copy + Fn(&T) -> Result<Type<U>, E>,
      g: impl Copy + Fn(&T) -> Result<TypeTuple<U>, E>,
    ) -> Result<TypeScheme<U>, E>
  {
    Ok(TypeScheme(self.0, self.1.try_map(f, g)?))
  }
}

impl TypeAtom {
  pub fn as_str(&self) -> &'static str {
    match self {
      &Self::Bool => "bool",
      &Self::Float64 => "float64",
      &Self::Int64 => "int64",
    }
  }
}

impl Display for TypeAtom {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

impl<T: Display> Display for Type<T> {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
    | &Type::Array(ref a) =>
      write!(f, "Array[{}]", a),
    | &Type::Atom(t) =>
      write!(f, "{}", t),
    | &Type::Fun(ref a, ref b) =>
      write!(f, "fun({}) -> {}", CommaSeparatedList(a), b),
    | &Type::Var(ref x) =>
      write!(f, "'{}", x),
    }
  }
}

impl<T: Display> Display for TypeTuple<T> {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
    | &TypeTuple::Tuple(ref t) =>
      write!(f, "({})", CommaSeparatedList(t)),
    | &TypeTuple::Var(ref x) =>
      write!(f, "'{}", x),
    }
  }
}

impl<T: Display> Display for TypeScheme<T> {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    if self.0 == 0 {
      write!(f, "{}", self.1)
    } else {
      write!(f, "∀")?;
      for i in 0 .. self.0 { write!(f, " '{}", i)?; }
      write!(f, " . {}", self.1)
    }
  }
}
