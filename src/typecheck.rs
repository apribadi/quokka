#![allow(unused)]

use crate::prelude::*;
use crate::ssa_0::Cmp;
use crate::ssa_0::Inst;
use crate::ssa_0::Module;
use crate::ssa_0::Op1;
use crate::ssa_0::Op2;
use crate::ssa_1::PrimOp1;
use crate::ssa_1::PrimOp2;
use crate::type_::Type;
use crate::type_::TypeAtom;
use crate::type_::TypeScheme;
use crate::type_::TypeTuple;
use crate::unionfind::UnionFind;

pub fn typecheck(module: &Module)
  -> Result<(), TypeError>
{
  let mut solver = Solver::new();

  let mut typing =
    list::map(&module.code, |inst|
      match inst {
      | &Inst::Label(m, n) =>
        InstType::Label(
          list::init(m, |_| solver.fresh()),
          list::init(n, |_| solver.fresh())),
      | &Inst::ConstBool(..) =>
        InstType::Value(solver.instantiate_atom(TypeAtom::Bool)),
      | &Inst::ConstI64(..) =>
        InstType::Value(solver.instantiate_atom(TypeAtom::I64)),
      | &Inst::Pop(..) =>
        InstType::Value(solver.fresh()),
      | &Inst::Cmp(op, ..) =>
        InstType::Op2(solver.fresh(), resolve_cmp(op)),
      | &Inst::Op1(op, ..) =>
        InstType::Op1(solver.fresh(), resolve_op1(op)),
      | &Inst::Op2(op, ..) =>
        InstType::Op2(solver.fresh(), resolve_op2(op)),
      | &Inst::Put(..)
      | &Inst::Const(..)
      | &Inst::DefLocal(..)
      | &Inst::GetLocal(..)
      | &Inst::SetLocal(..)
      | &Inst::GetField(..)
      | &Inst::SetField(..)
      | &Inst::GetIndex(..)
      | &Inst::SetIndex(..)
      | &Inst::Not(..)
      | &Inst::Jump(..)
      | &Inst::Cond(..)
      | &Inst::Call(..)
      | &Inst::TailCall(..)
      | &Inst::Ret
      | &Inst::Fail => {
        InstType::Nil
      }
      }
    );

  Err(TypeError::Error)
}

fn resolve_cmp(op: Cmp) -> PrimOp2 {
  match op {
  | Cmp::Eq => PrimOp2::CmpEqI64,
  | Cmp::Le => PrimOp2::CmpLeI64,
  | Cmp::Lt => PrimOp2::CmpLtI64,
  }
}

fn resolve_op1(op: Op1) -> PrimOp1 {
  match op {
  | Op1::BitNot => PrimOp1::BitNotI64,
  | Op1::Neg => PrimOp1::NegI64,
  }
}

fn resolve_op2(op: Op2) -> PrimOp2 {
  match op {
  | Op2::Add => PrimOp2::AddI64,
  | Op2::BitAnd => PrimOp2::BitAndI64,
  | Op2::BitOr => PrimOp2::BitOrI64,
  | Op2::BitXor => PrimOp2::BitXorI64,
  | Op2::Div => PrimOp2::DivI64,
  | Op2::Mul => PrimOp2::MulI64,
  | Op2::Rem => PrimOp2::RemI64,
  | Op2::Shl => PrimOp2::ShlI64,
  | Op2::Shr => PrimOp2::ShrI64,
  | Op2::Sub => PrimOp2::SubI64,
  }
}

pub enum TypeError {
  Error
}

#[derive(Clone, Copy)]
pub struct TypeId(pub usize);

enum InstType {
  Nil,
  Label(Box<[TypeId]>, Box<[TypeId]>),
  Op1(TypeId, PrimOp1),
  Op2(TypeId, PrimOp2),
  Value(TypeId),
}

enum TypeState {
  Array(TypeId),
  Atom(TypeAtom),
  Error,
  Fresh,
  Fun(Box<[TypeId]>, TypeId),
  Tuple(Box<[TypeId]>),
}

struct Ctx {
  typing: Box<[InstType]>,
  solver: Solver,
}

struct Solver {
  find: UnionFind<TypeState>,
  todo: Vec<(TypeId, TypeId)>,
}

impl Solver {
  fn new() -> Self {
    Self {
      find: UnionFind::new(),
      todo: Vec::new(),
    }
  }

  fn fresh(&mut self) -> TypeId {
    TypeId(self.find.push(TypeState::Fresh))
  }

  fn instantiate_array(&mut self, a: TypeId) -> TypeId {
    TypeId(self.find.push(TypeState::Array(a)))
  }

  fn instantiate_atom(&mut self, t: TypeAtom) -> TypeId {
    TypeId(self.find.push(TypeState::Atom(t)))
  }

  fn instantiate(&mut self, t: &TypeScheme) -> TypeId {
    let bound: Box<[TypeId]> = list::init(t.0, |_| self.fresh());
    self.instantiate_type(&bound, &t.1)
  }

  fn instantiate_type(&mut self, bound: &[TypeId], t: &Type) -> TypeId {
    match t {
    | &Type::Array(ref a) => {
      let a = self.instantiate_type(bound, a);
      self.instantiate_array(a)
    }
    | &Type::Atom(t) => {
      self.instantiate_atom(t)
    }
    | &Type::Fun(ref a, ref b) => {
      let a = list::map(a, |u| self.instantiate_type(bound, u));
      let b = self.instantiate_tuple(bound, b);
      TypeId(self.find.push(TypeState::Fun(a, b)))
    }
    | &Type::Var(t) => {
      bound[t]
    }
    }
  }

  fn instantiate_tuple(&mut self, bound: &[TypeId], t: &TypeTuple) -> TypeId {
    match t {
    | &TypeTuple::Tuple(ref t) => {
      let t = list::map(t, |a| self.instantiate_type(bound, a));
      TypeId(self.find.push(TypeState::Tuple(t)))
    }
    | &TypeTuple::Var(t) => {
      bound[t]
    }
    }
  }

  fn unify(&mut self, t: TypeId, u: TypeId) {
    self.todo.push((t, u));
  }

  fn unify_array(&mut self, s: TypeId, a: TypeId) {
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::Array(a);
    }
    | &mut TypeState::Array(b) => {
      self.todo.push((a, b));
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  fn unify_atom(&mut self, s: TypeId, t: TypeAtom) {
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::Atom(t);
    }
    | &mut TypeState::Atom(u) if t == u => {
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  /*
  fn unify_fun(&mut self, s: TypeId, a: TypeId, b: TypeId) {
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::Fun(a, b);
    }
    | &mut TypeState::Fun(c, d) => {
      self.todo.push((a, c));
      self.todo.push((b, d));
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }
  */

  fn unify_tuple<'a, T>(&mut self, s: TypeId, t: T)
  where
    T: IntoIterator<IntoIter: ExactSizeIterator<Item = &'a TypeId>>
  {
    let t = t.into_iter();
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::Tuple(t.copied().collect());
    }
    | &mut TypeState::Tuple(ref u) if t.len() == u.len() => {
      for (&a, &b) in t.zip(u) {
        self.todo.push((a, b));
      }
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  fn propagate(&mut self) {
    while let Some((t, u)) = self.todo.pop() {
      match self.find.union(t.0, u.0) {
      | (&mut _, None | Some(TypeState::Fresh)) => {
      }
      | (state @ &mut TypeState::Fresh, Some(u)) => {
        *state = u;
      }
      | (&mut TypeState::Array(a), Some(TypeState::Array(b))) => {
        self.todo.push((a, b));
      }
      | (&mut TypeState::Atom(t), Some(TypeState::Atom(u))) if t == u => {
      }
      | (&mut TypeState::Fun(ref a, b), Some(TypeState::Fun(ref c, d))) if a.len() == c.len() => {
        for (&u, &v) in a.iter().zip(c.iter()) {
          self.todo.push((u, v));
        }
        self.todo.push((b, d));
      }
      | (&mut TypeState::Tuple(ref t), Some(TypeState::Tuple(ref u))) if t.len() == u.len() => {
        for (&a, &b) in t.iter().zip(u.iter()) {
          self.todo.push((a, b));
        }
      }
      | (state, _) => {
        *state = TypeState::Error;
      }
      }
    }
  }
}
