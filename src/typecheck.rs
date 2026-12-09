#![allow(unused)]

use crate::prelude::*;
use crate::ssa_0::Cmp;
use crate::ssa_0::Inst;
use crate::ssa_0::Module;
use crate::ssa_0::Op1;
use crate::ssa_0::Op2;
use crate::primop::PrimOp1;
use crate::primop::PrimOp2;
use crate::symbol::Symbol;
use crate::type_::Type;
use crate::type_::TypeAtom;
use crate::type_::TypeScheme;
use crate::type_::TypeTuple;
use crate::unionfind::UnionFind;

pub fn typecheck(module: &Module)
  -> Result<Box<[TypeAnnot]>, TypeError>
{
  let mut global_environment: HashMap<Symbol, TypeScheme> = HashMap::new();
  let mut letrec_environment: HashMap<Symbol, TypeId> = HashMap::new();
  let mut solver = Solver::new();

  let mut code =
    list::map(&module.code, |inst|
      match inst {
      | &Inst::Label(m, n) =>
        InstTyped::Label(
          list::init(m, |_| solver.fresh()),
          list::init(n, |_| solver.fresh())),
      | &Inst::ConstBool(x) =>
        InstTyped::ConstBool(x, solver.instantiate_atom(TypeAtom::Bool)),
      | &Inst::ConstI64(x) =>
        InstTyped::ConstI64(x, solver.instantiate_atom(TypeAtom::I64)),
      | &Inst::Cmp(op, x, y) =>
        InstTyped::Cmp(op, x, y, resolve_cmp(op), solver.fresh()),
      | &Inst::Op1(op, x) =>
        InstTyped::Op1(op, x, resolve_op1(op), solver.fresh()),
      | &Inst::Op2(op, x, y) =>
        InstTyped::Op2(op, x, y, resolve_op2(op), solver.fresh()),
      | &Inst::Const(s) =>
        InstTyped::Const(s, solver.fresh()),
      | &Inst::Pop(i) =>
        InstTyped::Pop(i, solver.fresh()),
      | &Inst::DefLocal(x) =>
        InstTyped::DefLocal(x, solver.fresh()),
      | &Inst::GetLocal(x) =>
        InstTyped::GetLocal(x, solver.fresh()),
      | &Inst::Put(..)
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
        InstTyped::Fail
      }
      }
    );

  let mut block_args: &[TypeId] = &[];
  let mut block_outs: &[TypeId] = &[];

  for f in module.funs.iter() {
    for inst in f.pos .. f.pos + f.len {
      match &code[inst] {
      | &InstTyped::Label(ref a, ref b) => {
        block_args = a;
        block_outs = b;
      }
      | &InstTyped::Pop(i, t) => {
        solver.unify(t, block_args[i]);
      }
      | &InstTyped::Cmp(_, _, _, primop, t) => {
        solver.unify_atom(t, primop.out_type());
      }
      | _ => {
      }
      }
    }

    solver.propagate();
  }

  let annot =
    list::try_map(&code,  |inst_type| {
      let annot =
        match inst_type {
        | &InstTyped::Label(ref a, ref b) =>
          TypeAnnot::Label(
            list::try_map(a, |&u| solver.resolve_type(u))?,
            list::try_map(b, |&v| solver.resolve_type(v))?),
        | &InstTyped::DefLocal(_, t) =>
          TypeAnnot::Local(solver.resolve_type(t)?),
        | &InstTyped::GetLocal(_, t) =>
          TypeAnnot::Value(solver.resolve_type(t)?),
        | &InstTyped::Cmp(_, _, _, op, t) =>
          TypeAnnot::Op2(op, solver.resolve_type(t)?),
        | &InstTyped::Op1(_, _, primop, t) =>
          TypeAnnot::Op1(primop, solver.resolve_type(t)?),
        | &InstTyped::Op2(_, _, _, op, t) =>
          TypeAnnot::Op2(op, solver.resolve_type(t)?),
        | &InstTyped::Pop(_, t) =>
          TypeAnnot::Value(solver.resolve_type(t)?),
        | &InstTyped::ConstBool(_, t) =>
          TypeAnnot::Value(solver.resolve_type(t)?),
        | &InstTyped::ConstI64(_, t) =>
          TypeAnnot::Value(solver.resolve_type(t)?),
        | &InstTyped::Const(_, t) =>
          TypeAnnot::Value(solver.resolve_type(t)?),
        | _ =>
          TypeAnnot::Nil,
        };
      Ok(annot)
    })?;

  Ok(annot)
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

#[derive(Debug)]
pub enum TypeError {
  Error
}

#[derive(Clone, Copy, Debug)]
struct TypeId(usize);

enum InstType {
  Label(Box<[TypeId]>, Box<[TypeId]>),
  Local(TypeId),
  Nil,
  PrimOp1(PrimOp1, TypeId),
  PrimOp2(PrimOp2, TypeId),
  Value(TypeId),
}

type Index = usize;
type Label = usize;
type Local = usize;
type Value = usize;

enum InstTyped {
  Label(Box<[TypeId]>, Box<[TypeId]>),
  Pop(Index, TypeId),
  Put(Index, Value, TypeId),
  Const(Symbol, TypeId),
  ConstBool(bool, TypeId),
  ConstI64(i64, TypeId),
  DefLocal(Value, TypeId),
  GetLocal(Local, TypeId),
  SetLocal(Local, Value),
  GetField(Value, Symbol, TypeId),
  SetField(Value, Symbol, Value),
  GetIndex(Value, Value, TypeId),
  SetIndex(Value, Value, Value),
  Cmp(Cmp, Value, Value, PrimOp2, TypeId),
  Not(Value, TypeId),
  Op1(Op1, Value, PrimOp1, TypeId),
  Op2(Op2, Value, Value, PrimOp2, TypeId),
  Jump(Label),
  Cond(Value, Label, Label),
  Call(Value, Label),
  TailCall(Value),
  Ret,
  Fail,
}

#[derive(Debug)]
pub enum TypeAnnot {
  Label(Box<[Type]>, Box<[Type]>),
  Local(Type),
  Nil,
  Op1(PrimOp1, Type),
  Op2(PrimOp2, Type),
  Value(Type),
}

enum TypeState {
  Array(TypeId),
  Atom(TypeAtom),
  Error,
  Fresh,
  Fun(Box<[TypeId]>, TypeId),
  Tuple(Box<[TypeId]>),
  Var(usize),
}

pub struct Solver {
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

  /*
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
  */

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
  */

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
        for (&u, &v) in zip(a, c) {
          self.todo.push((u, v));
        }
        self.todo.push((b, d));
      }
      | (&mut TypeState::Tuple(ref t), Some(TypeState::Tuple(ref u))) if t.len() == u.len() => {
        for (&a, &b) in zip(t, u) {
          self.todo.push((a, b));
        }
      }
      | (state, _) => {
        *state = TypeState::Error;
      }
      }
    }
  }

  fn resolve_type(&self, t: TypeId) -> Result<Type, TypeError> {
    // TODO: handle recursive types
    let t =
      match &self.find[t.0] {
      | &TypeState::Array(a) =>
        Type::Array(Box::new(self.resolve_type(a)?)),
      | &TypeState::Atom(t) =>
        Type::Atom(t),
      | &TypeState::Fun(ref a, b) =>
        Type::Fun(list::try_map(&a, |&u| self.resolve_type(u))?, self.resolve_type_tuple(b)?),
      | &TypeState::Var(i) =>
        Type::Var(i),
      | _ =>
        Type::Var(999)
        // return Err(TypeError::Error),
      };
    Ok(t)
  }

  fn resolve_type_tuple(&self, t: TypeId) -> Result<TypeTuple, TypeError> {
    let t =
      match &self.find[t.0] {
      | &TypeState::Tuple(ref t) =>
        TypeTuple::Tuple(list::try_map(&t, |&u| self.resolve_type(u))?),
      | &TypeState::Var(i) =>
        TypeTuple::Var(i),
      | _ =>
        TypeTuple::Var(999)
        // return Err(TypeError::Error),
      };
    Ok(t)
  }
}

impl std::fmt::Display for TypeAnnot {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
    | Self::Label(t, u) => write!(f, " : {:?} {:?}", t, u),
    | Self::Local(t) => write!(f, " : Local {:?}", t),
    | Self::Nil => Ok(()),
    | Self::Op1(op, t) => write!(f, " : {} {:?}", op, t),
    | Self::Op2(op, t) => write!(f, " : {} {:?}", op, t),
    | Self::Value(t) => write!(f, " : {:?}", t),
    }
  }
}

