#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TypeAtom {
  Bool,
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

pub enum Type {
  Array(Box<Type>),
  Atom(TypeAtom),
  Fun(Box<[Type]>, TypeTuple),
  Var(usize),
}

pub enum TypeTuple {
  Tuple(Box<[Type]>),
  Var(usize),
}

pub struct TypeScheme(pub usize, pub Type);
