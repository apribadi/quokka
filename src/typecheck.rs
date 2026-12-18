// #![allow(unused)]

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
  -> Result<(HashMap<Symbol, TypeScheme<usize>>, Box<[InstTyped<Type<usize>>]>), TypeError>
{
  let global_environment: HashMap<Symbol, TypeScheme<usize>> = HashMap::new();
  let mut module_environment: HashMap<Symbol, TypeScheme<TypeVar>> = HashMap::new();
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
        InstTyped::ConstBool(x, solver.construct_atom(TypeAtom::Bool)),
      | &Inst::ConstFloat64(x) =>
        InstTyped::ConstFloat64(x, solver.construct_atom(TypeAtom::Float64)),
      | &Inst::ConstInt64(x) =>
        InstTyped::ConstInt64(x, solver.construct_atom(TypeAtom::Int64)),
      | &Inst::Cmp(op, x, y) =>
        InstTyped::Cmp(op, x, y, Either::Left(solver.fresh()), solver.construct_atom(TypeAtom::Bool)),
      | &Inst::Op1(op, x) =>
        InstTyped::Op1(op, x, Either::Left(solver.fresh()), solver.construct_unknown_atom()),
      | &Inst::Op2(op, x, y) =>
        InstTyped::Op2(op, x, y, Either::Left(solver.fresh()), solver.construct_unknown_atom()),
      | &Inst::Instantiate(s) =>
        InstTyped::Instantiate(s, solver.fresh()),
      | &Inst::Pop(i) =>
        InstTyped::Pop(i, solver.fresh()),
      | &Inst::DefLocal(x) =>
        InstTyped::DefLocal(x, solver.fresh()),
      | &Inst::GetLocal(x) =>
        InstTyped::GetLocal(x, solver.fresh()),
      | &Inst::Put(i, x) =>
        InstTyped::Put(i, x),
      | &Inst::SetLocal(v, x) =>
        InstTyped::SetLocal(v, x),
      | &Inst::GetField(x, s) =>
        InstTyped::GetField(x, s, solver.fresh()),
      | &Inst::SetField(x, s, y) =>
        InstTyped::SetField(x, s, y),
      | &Inst::GetIndex(x, y) =>
        InstTyped::GetIndex(x, y, solver.fresh()),
      | &Inst::SetIndex(x, y, z) =>
        InstTyped::SetIndex(x, y, z),
      | &Inst::Not(x) =>
        InstTyped::Not(x, solver.construct_atom(TypeAtom::Bool)),
      | &Inst::Jump(a) =>
        InstTyped::Jump(a),
      | &Inst::Cond(x, a, b) =>
        InstTyped::Cond(x, a, b),
      | &Inst::Call(x, a) =>
        InstTyped::Call(x, a),
      | &Inst::TailCall(x) =>
        InstTyped::TailCall(x),
      | &Inst::Ret =>
        InstTyped::Ret,
      | &Inst::Fail =>
        InstTyped::Fail,
      }
    );

  for f in module.funs.iter() {
    let mut block_args: &[TypeId] = &[];
    let mut block_outs: &[TypeId] = &[];
    let ret = solver.fresh();
    let fun = solver.construct_fun(label_type(&code, f.pos), ret);
    if let Some(name) = f.name {
      let _ = letrec_environment.insert(name, fun);
    }

    for inst in f.pos .. f.pos + f.len {
      match &code[inst] {
      | &InstTyped::Label(ref a, ref b) => {
        block_args = a;
        block_outs = b;
      }
      | &InstTyped::Pop(i, t) => {
        solver.unify(block_args[i], t);
      }
      | &InstTyped::Put(i, x) => {
        solver.unify(block_outs[i], value_type(&code, x));
      }
      | &InstTyped::Instantiate(s, t) => {
        if let Some(&u) = letrec_environment.get(&s) {
          solver.unify(t, u);
        } else if let Some(u) = module_environment.get(&s) {
          let u = solver.instantiate_partial(u);
          solver.unify(t, u);
        } else if let Some(u) = global_environment.get(&s) {
          // TODO: convert when constructing global enbironment
          let u = solver.instantiate(u);
          solver.unify(t, u);
        } else {
          // unbound variable
          // return Err(TypeError::Error);
        }
      }
      | &InstTyped::ConstBool(_, _)
      | &InstTyped::ConstFloat64(_, _)
      | &InstTyped::ConstInt64(_, _) => {
      }
      | &InstTyped::DefLocal(x, t) => {
        solver.unify(value_type(&code, x), t);
      }
      | &InstTyped::GetLocal(v, t) => {
        solver.unify(local_type(&code, v), t);
      }
      | &InstTyped::SetLocal(v, x) => {
        solver.unify(local_type(&code, v), value_type(&code, x));
      }
      | &InstTyped::GetField(x, s, t) => {
        // TODO:
        let _ = x;
        let _ = s;
        let _ = t;
      }
      | &InstTyped::SetField(x, s, y) => {
        // TODO:
        let _ = x;
        let _ = s;
        let _ = y;
      }
      | &InstTyped::GetIndex(x, y, t) => {
        solver.unify_array(value_type(&code, x), t);
        solver.unify_atom(value_type(&code, y), TypeAtom::Int64);
      }
      | &InstTyped::SetIndex(x, y, z) => {
        solver.unify_array(value_type(&code, x), value_type(&code, z));
        solver.unify_atom(value_type(&code, y), TypeAtom::Int64);
      }
      | &InstTyped::Cmp(_, x, y, u, _) => {
        let Either::Left(u) = u else { unreachable!() };
        let x = value_type(&code, x);
        let y = value_type(&code, y);
        solver.unify(x, u);
        solver.unify(x, y);
        solver.unify_unknown_atom(x);
      }
      | &InstTyped::Not(x, _) => {
        solver.unify_atom(value_type(&code, x), TypeAtom::Bool);
      }
      | &InstTyped::Op1(Op1::BitNot, x, u, t) => {
        let Either::Left(u) = u else { unreachable!() };
        let x = value_type(&code, x);
        solver.unify(x, u);
        solver.unify_atom(x, TypeAtom::Int64);
        solver.unify_atom(t, TypeAtom::Int64);
      }
      | &InstTyped::Op1(Op1::Neg, x, u, t) => {
        let Either::Left(u) = u else { unreachable!() };
        let x = value_type(&code, x);
        solver.unify(x, u);
        solver.unify(x, t);
      }
      | &InstTyped::Op2(Op2::Add | Op2::Div | Op2::Mul | Op2::Sub, x, y, u, t) => {
        let Either::Left(u) = u else { unreachable!() };
        let x = value_type(&code, x);
        solver.unify(x, u);
        solver.unify(x, t);
        solver.unify(value_type(&code, y), t);
      }
      | &InstTyped::Op2(
            Op2::Rem | Op2::BitAnd | Op2::BitOr | Op2::BitXor | Op2::Shl | Op2::Shr,
            x, y, u, t
          ) => {
        let Either::Left(u) = u else { unreachable!() };
        let x = value_type(&code, x);
        solver.unify(x, u);
        solver.unify_atom(x, TypeAtom::Int64);
        solver.unify_atom(value_type(&code, y), TypeAtom::Int64);
        solver.unify_atom(t, TypeAtom::Int64);
      }
      | &InstTyped::Jump(a) => {
        for (&t, &u) in zip(block_outs, label_type(&code, a)) {
          solver.unify(t, u);
        }
      }
      | &InstTyped::Cond(x, a, b) => {
        solver.unify_atom(value_type(&code, x), TypeAtom::Bool);
        for (&t, (&u, &v)) in zip(block_outs, zip(label_type(&code, a), label_type(&code, b))) {
          solver.unify(t, u);
          solver.unify(t, v);
        }
      }
      | &InstTyped::Call(f, a) => {
        let y = solver.construct_tuple(label_type(&code, a));
        solver.unify_fun(value_type(&code, f), block_outs, y);
      }
      | &InstTyped::TailCall(f) => {
        solver.unify_fun(value_type(&code, f), block_outs, ret);
      }
      | &InstTyped::Ret => {
        solver.unify_tuple(ret, block_outs);
      }
      | &InstTyped::Fail => {
      }
      }
    }

    solver.propagate();

    for (s, t) in letrec_environment.drain() {
      let _ = module_environment.insert(s, solver.generalize(t)?);
    }
  }

  for inst in code.iter_mut() {
    match inst {
    | &mut InstTyped::Cmp(op, _, _, ref mut primop @ Either::Left(u), _) => {
      *primop =
        match (op, solver.resolve_atom(u)?) {
        | (Cmp::Eq, TypeAtom::Float64) => Either::Right(PrimOp2::CmpEqFloat64),
        | (Cmp::Eq, TypeAtom::Int64) => Either::Right(PrimOp2::CmpEqInt64),
        | (Cmp::Le, TypeAtom::Float64) => Either::Right(PrimOp2::CmpLeFloat64),
        | (Cmp::Le, TypeAtom::Int64) => Either::Right(PrimOp2::CmpLeInt64),
        | (Cmp::Lt, TypeAtom::Float64) => Either::Right(PrimOp2::CmpLtFloat64),
        | (Cmp::Lt, TypeAtom::Int64) => Either::Right(PrimOp2::CmpLtInt64),
        | _ => { return Err(TypeError::Error); }
        }
    }
    | &mut InstTyped::Op1(op, _, ref mut primop @ Either::Left(u), _) => {
      match (op, solver.resolve_atom(u)?) {
      | (Op1::BitNot, TypeAtom::Int64) => { *primop = Either::Right(PrimOp1::BitNotInt64); }
      | (Op1::Neg, TypeAtom::Float64) => { *primop = Either::Right(PrimOp1::NegFloat64); }
      | (Op1::Neg, TypeAtom::Int64) => { *primop = Either::Right(PrimOp1::NegInt64); }
      | _ => { return Err(TypeError::Error); }
      }
    }
    | &mut InstTyped::Op2(op, _, _, ref mut primop @ Either::Left(u), _) => {
      *primop =
        match (op, solver.resolve_atom(u)?) {
        | (Op2::Add, TypeAtom::Float64) => Either::Right(PrimOp2::AddFloat64),
        | (Op2::Add, TypeAtom::Int64) => Either::Right(PrimOp2::AddInt64),
        | (Op2::BitAnd, TypeAtom::Int64) => Either::Right(PrimOp2::BitAndInt64),
        | (Op2::BitOr, TypeAtom::Int64) => Either::Right(PrimOp2::BitOrInt64),
        | (Op2::BitXor, TypeAtom::Int64) => Either::Right(PrimOp2::BitXorInt64),
        | (Op2::Div, TypeAtom::Float64) => Either::Right(PrimOp2::DivFloat64),
        | (Op2::Div, TypeAtom::Int64) => Either::Right(PrimOp2::DivInt64),
        | (Op2::Mul, TypeAtom::Float64) => Either::Right(PrimOp2::MulFloat64),
        | (Op2::Mul, TypeAtom::Int64) => Either::Right(PrimOp2::MulInt64),
        | (Op2::Rem, TypeAtom::Int64) => Either::Right(PrimOp2::RemInt64),
        | (Op2::Shl, TypeAtom::Int64) => Either::Right(PrimOp2::ShlInt64),
        | (Op2::Shr, TypeAtom::Int64) => Either::Right(PrimOp2::ShrInt64),
        | (Op2::Sub, TypeAtom::Float64) => Either::Right(PrimOp2::SubFloat64),
        | (Op2::Sub, TypeAtom::Int64) => Either::Right(PrimOp2::SubInt64),
        | _ => { return Err(TypeError::Error); }
        }
    }
    | _ => {
    }
    }
  }

  let code =
    list::try_map(&code, |inst|
      inst.try_map_type(|&t| solver.resolve_type(t)))?;

  let mut module_environment_: HashMap<Symbol, TypeScheme<usize>> = HashMap::new();

  for (&s, t) in module_environment.iter() {
    let t =
      t.try_map(
          |u| match u {
          | &TypeVar::Var(n) => Ok(Type::Var(n)),
          | &TypeVar::UnknownAtom(x) => solver.resolve_type(x),
          },
          |u| match u {
          | &TypeVar::Var(n) => Ok(TypeTuple::Var(n)),
          | &TypeVar::UnknownAtom(_) => unreachable!(),
          },
        )?;
    let _ = module_environment_.insert(s, t);
  }

  Ok((module_environment_, code))
}

/*
fn resolve_cmp(op: Cmp) -> PrimOp2 {
  match op {
  | Cmp::Eq => PrimOp2::CmpEqInt64,
  | Cmp::Le => PrimOp2::CmpLeInt64,
  | Cmp::Lt => PrimOp2::CmpLtInt64,
  }
}

fn resolve_op1(op: Op1) -> PrimOp1 {
  match op {
  | Op1::BitNot => PrimOp1::BitNotInt64,
  | Op1::Neg => PrimOp1::NegInt64,
  }
}

fn resolve_op2(op: Op2) -> PrimOp2 {
  match op {
  | Op2::Add => PrimOp2::AddInt64,
  | Op2::BitAnd => PrimOp2::BitAndInt64,
  | Op2::BitOr => PrimOp2::BitOrInt64,
  | Op2::BitXor => PrimOp2::BitXorInt64,
  | Op2::Div => PrimOp2::DivInt64,
  | Op2::Mul => PrimOp2::MulInt64,
  | Op2::Rem => PrimOp2::RemInt64,
  | Op2::Shl => PrimOp2::ShlInt64,
  | Op2::Shr => PrimOp2::ShrInt64,
  | Op2::Sub => PrimOp2::SubInt64,
  }
}
*/

fn local_type<T: Copy>(code: &[InstTyped<T>], index: usize) -> T {
  match &code[index] {
  | &InstTyped::DefLocal(_, t) =>
    t,
  | _ =>
    unreachable!()
  }
}

fn value_type<T: Copy>(code: &[InstTyped<T>], index: usize) -> T {
  match &code[index] {
  | &InstTyped::Pop(_, t)
  | &InstTyped::Instantiate(_, t)
  | &InstTyped::ConstBool(_, t)
  | &InstTyped::ConstFloat64(_, t)
  | &InstTyped::ConstInt64(_, t)
  | &InstTyped::GetLocal(_, t)
  | &InstTyped::GetField(_, _, t)
  | &InstTyped::GetIndex(_, _, t)
  | &InstTyped::Cmp(_, _, _, _, t)
  | &InstTyped::Not(_, t)
  | &InstTyped::Op1(_, _, _, t)
  | &InstTyped::Op2(_, _, _, _, t) =>
    t,
  | _ =>
    unreachable!()
  }
}

fn label_type<T>(code: &[InstTyped<T>], index: usize) -> &[T] {
  match &code[index] {
  | &InstTyped::Label(ref t, _) =>
    t,
  | _ =>
    unreachable!()
  }
}

#[derive(Debug)]
pub enum TypeError {
  Error
}

#[derive(Clone, Copy, Debug)]
struct TypeId(usize);

type Index = usize;
type Label = usize;
type Local = usize;
type Value = usize;

pub enum InstTyped<T> {
  Label(Box<[T]>, Box<[T]>),
  Pop(Index, T),
  Put(Index, Value),
  Instantiate(Symbol, T),
  ConstBool(bool, T),
  ConstFloat64(f64, T),
  ConstInt64(i64, T),
  DefLocal(Value, T),
  GetLocal(Local, T),
  SetLocal(Local, Value),
  GetField(Value, Symbol, T),
  SetField(Value, Symbol, Value),
  GetIndex(Value, Value, T),
  SetIndex(Value, Value, Value),
  Cmp(Cmp, Value, Value, Either<T, PrimOp2>, T),
  Not(Value, T),
  Op1(Op1, Value, Either<T, PrimOp1>, T),
  Op2(Op2, Value, Value, Either<T, PrimOp2>, T),
  Jump(Label),
  Cond(Value, Label, Label),
  Call(Value, Label),
  TailCall(Value),
  Ret,
  Fail,
}

enum TypeState {
  Array(TypeId),
  Atom(TypeAtom),
  Error,
  Fresh,
  Fun(Box<[TypeId]>, TypeId),
  Tuple(Box<[TypeId]>),
  UnknownAtom,
  Var(usize),
}

enum TypeVar {
  Var(usize),
  UnknownAtom(TypeId),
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

  fn construct_array(&mut self, a: TypeId) -> TypeId {
    TypeId(self.find.push(TypeState::Array(a)))
  }

  fn construct_atom(&mut self, t: TypeAtom) -> TypeId {
    TypeId(self.find.push(TypeState::Atom(t)))
  }

  fn construct_unknown_atom(&mut self) -> TypeId {
    TypeId(self.find.push(TypeState::UnknownAtom))
  }

  fn construct_fun<'a>(
      &mut self,
      a: impl IntoIterator<Item = &'a TypeId>,
      b: TypeId
    ) -> TypeId
  {
    TypeId(self.find.push(TypeState::Fun(a.into_iter().copied().collect(), b)))
  }

  fn construct_tuple<'a>(&mut self, t: impl IntoIterator<Item = &'a TypeId>) -> TypeId {
    TypeId(self.find.push(TypeState::Tuple(t.into_iter().copied().collect())))
  }

  fn instantiate_partial(&mut self, t: &TypeScheme<TypeVar>) -> TypeId {
    let bound: Box<[TypeId]> = list::init(t.0, |_| self.fresh());
    self.instantiate_type(
        &t.1,
        |u| match u {
        | &TypeVar::Var(n) => bound[n],
        | &TypeVar::UnknownAtom(x) => x,
        }
      )
  }

  fn instantiate(&mut self, t: &TypeScheme<usize>) -> TypeId {
    let bound: Box<[TypeId]> = list::init(t.0, |_| self.fresh());
    self.instantiate_type(&t.1, |&n| bound[n])
  }

  fn instantiate_type<T>(&mut self, t: &Type<T>, f: impl Copy + Fn(&T) -> TypeId) -> TypeId {
    match t {
    | &Type::Array(ref a) => {
      let a = self.instantiate_type(a, f);
      self.construct_array(a)
    }
    | &Type::Atom(t) => {
      self.construct_atom(t)
    }
    | &Type::Fun(ref a, ref b) => {
      let a = list::map(a, |u| self.instantiate_type(u, f));
      let b = self.instantiate_tuple(b, f);
      TypeId(self.find.push(TypeState::Fun(a, b)))
    }
    | &Type::Var(ref t) => {
      f(t)
    }
    }
  }

  fn instantiate_tuple<T>(&mut self, t: &TypeTuple<T>, f: impl Copy + Fn(&T) -> TypeId) -> TypeId {
    match t {
    | &TypeTuple::Tuple(ref t) => {
      let t = list::map(t, |a| self.instantiate_type(a, f));
      TypeId(self.find.push(TypeState::Tuple(t)))
    }
    | &TypeTuple::Var(ref t) => {
      f(t)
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
    | state @ (&mut TypeState::Fresh | &mut TypeState::UnknownAtom) => {
      *state = TypeState::Atom(t);
    }
    | &mut TypeState::Atom(u) if t == u => {
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  fn unify_unknown_atom(&mut self, s: TypeId) {
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::UnknownAtom;
    }
    | &mut TypeState::Atom(_) | &mut TypeState::UnknownAtom => {
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  fn unify_fun<'a>(
      &mut self,
      s: TypeId,
      a: impl IntoIterator<IntoIter: ExactSizeIterator<Item = &'a TypeId>>,
      b: TypeId
  ) {
    let a = a.into_iter();
    match &mut self.find[s.0] {
    | state @ &mut TypeState::Fresh => {
      *state = TypeState::Fun(a.copied().collect(), b);
    }
    | &mut TypeState::Fun(ref c, d) if a.len() == c.len() => {
      for (&u, &v) in zip(a, c) {
        self.todo.push((u, v));
      }
      self.todo.push((b, d));
    }
    | state => {
      *state = TypeState::Error;
    }
    }
  }

  fn unify_tuple<'a>(
      &mut self,
      s: TypeId,
      t: impl IntoIterator<IntoIter: ExactSizeIterator<Item = &'a TypeId>>
    )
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
      | (state @ &mut TypeState::UnknownAtom, Some(TypeState::Atom(t))) => {
        *state = TypeState::Atom(t);
      }
      | (&mut TypeState::UnknownAtom, Some(TypeState::UnknownAtom)) => {
      }
      | (&mut TypeState::Atom(_), Some(TypeState::UnknownAtom)) => {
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

  fn generalize(&mut self, t: TypeId) -> Result<TypeScheme<TypeVar>, TypeError> {
    // TODO: generalize each strongly connected component together

    // TODO: to handle recursive types, replace TypeState with a black-hole when
    // we reach it, and restore the old state after traversing descendant types

    let mut count = 0;
    let t = self.generalize_type(&mut count, t)?;
    Ok(TypeScheme(count, t))
  }

  fn generalize_type(&mut self, count: &mut usize, t: TypeId) -> Result<Type<TypeVar>, TypeError> {
    match &mut self.find[t.0] {
    | state @ &mut TypeState::Fresh => {
      let n = *count;
      *count += 1;
      *state = TypeState::Var(n);
      Ok(Type::Var(TypeVar::Var(n)))
    }
    | &mut TypeState::Array(a) =>
      Ok(Type::Array(Box::new(self.generalize_type(count, a)?))),
    | &mut TypeState::Atom(t) =>
      Ok(Type::Atom(t)),
    | &mut TypeState::Fun(ref a, b) => {
      let a = a.clone(); // ???
      let a = list::try_map(a, |u| self.generalize_type(count, u))?;
      let b = self.generalize_tuple(count, b)?;
      Ok(Type::Fun(a, b))
    }
    | &mut TypeState::UnknownAtom =>
      Ok(Type::Var(TypeVar::UnknownAtom(t))),
    | &mut TypeState::Var(n) =>
      Ok(Type::Var(TypeVar::Var(n))),
    | &mut TypeState::Tuple(..)
    | &mut TypeState::Error =>
      Err(TypeError::Error),
    }
  }

  fn generalize_tuple(&mut self, count: &mut usize, t: TypeId) -> Result<TypeTuple<TypeVar>, TypeError> {
    match &mut self.find[t.0] {
    | state @ &mut TypeState::Fresh => {
      let n = *count;
      *count += 1;
      *state = TypeState::Var(n);
      Ok(TypeTuple::Var(TypeVar::Var(n)))
    }
    | &mut TypeState::Tuple(ref t) => {
      let t = t.clone(); // ???
      Ok(TypeTuple::Tuple(list::try_map(t, |u| self.generalize_type(count, u))?))
    }
    | &mut TypeState::Var(n) =>
      Ok(TypeTuple::Var(TypeVar::Var(n))),
    | &mut TypeState::Array(..)
    | &mut TypeState::Atom(..)
    | &mut TypeState::Fun(..)
    | &mut TypeState::UnknownAtom
    | &mut TypeState::Error =>
      Err(TypeError::Error),
    }
  }

  fn resolve_atom(&self, t: TypeId) -> Result<TypeAtom, TypeError> {
    match &self.find[t.0] {
    | &TypeState::Atom(t) =>
      Ok(t),
    | _ =>
      Err(TypeError::Error),
    }
  }

  fn resolve_type(&self, t: TypeId) -> Result<Type<usize>, TypeError> {
    // TODO: handle recursive types
    match &self.find[t.0] {
    | &TypeState::Array(a) =>
      Ok(Type::Array(Box::new(self.resolve_type(a)?))),
    | &TypeState::Atom(t) =>
      Ok(Type::Atom(t)),
    | &TypeState::Fun(ref a, b) => {
      let a = list::try_map(a, |&u| self.resolve_type(u))?;
      let b = self.resolve_type_tuple(b)?;
      Ok(Type::Fun(a, b))
    }
    | &TypeState::Var(i) =>
      Ok(Type::Var(i)),
    | _ =>
      Err(TypeError::Error),
    }
  }

  fn resolve_type_tuple(&self, t: TypeId) -> Result<TypeTuple<usize>, TypeError> {
    match &self.find[t.0] {
    | &TypeState::Tuple(ref t) =>
      Ok(TypeTuple::Tuple(list::try_map(t, |&u| self.resolve_type(u))?)),
    | &TypeState::Var(i) =>
      Ok(TypeTuple::Var(i)),
    | _ =>
      Err(TypeError::Error),
    }
  }
}

impl<T> InstTyped<T> {
  fn try_map_type<U, E>(&self, f: impl Copy + Fn(&T) -> Result<U, E>) -> Result<InstTyped<U>, E> {
    let inst =
      match self {
      | &InstTyped::Label(ref a, ref b) =>
        InstTyped::Label(list::try_map(a, &f)?, list::try_map(b, &f)?),
      | &InstTyped::Pop(i, ref t) => InstTyped::Pop(i, f(t)?),
      | &InstTyped::Put(i, x) => InstTyped::Put(i, x),
      | &InstTyped::Instantiate(x, ref t) => InstTyped::Instantiate(x, f(t)?),
      | &InstTyped::ConstBool(x, ref t) => InstTyped::ConstBool(x, f(t)?),
      | &InstTyped::ConstFloat64(x, ref t) => InstTyped::ConstFloat64(x, f(t)?),
      | &InstTyped::ConstInt64(x, ref t) => InstTyped::ConstInt64(x, f(t)?),
      | &InstTyped::DefLocal(v, ref t) => InstTyped::DefLocal(v, f(t)?),
      | &InstTyped::GetLocal(v, ref t) => InstTyped::GetLocal(v, f(t)?),
      | &InstTyped::SetLocal(v, x) => InstTyped::SetLocal(v, x),
      | &InstTyped::GetField(x, s, ref t) => InstTyped::GetField(x, s, f(t)?),
      | &InstTyped::SetField(x, s, y) => InstTyped::SetField(x, s, y),
      | &InstTyped::GetIndex(x, y, ref t) => InstTyped::GetIndex(x, y, f(t)?),
      | &InstTyped::SetIndex(x, y, z) => InstTyped::SetIndex(x, y, z),
      | &InstTyped::Cmp(op, x, y, ref primop, ref t) => InstTyped::Cmp(op, x, y, primop.try_map_left(f)?, f(t)?),
      | &InstTyped::Not(x, ref t) => InstTyped::Not(x, f(t)?),
      | &InstTyped::Op1(op, x, ref primop, ref t) => InstTyped::Op1(op, x, primop.try_map_left(f)?, f(t)?),
      | &InstTyped::Op2(op, x, y, ref primop, ref t) => InstTyped::Op2(op, x, y, primop.try_map_left(f)?, f(t)?),
      | &InstTyped::Jump(a) => InstTyped::Jump(a),
      | &InstTyped::Cond(x, a, b) => InstTyped::Cond(x, a, b),
      | &InstTyped::Call(x, a) => InstTyped::Call(x, a),
      | &InstTyped::TailCall(x) => InstTyped::TailCall(x),
      | &InstTyped::Ret => InstTyped::Ret,
      | &InstTyped::Fail => InstTyped::Fail,
      };
    Ok(inst)
  }
}

impl<T: Debug + Display> Display for InstTyped<T> {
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
    | &Self::Cmp(op, x, y, Either::Right(primop), ref t) =>
      write!(f, "= %{} {} %{} : {} {}", x, op, y, primop, t),
    | &Self::Cmp(op, x, y, Either::Left(_), ref t) =>
      write!(f, "= %{} {} %{} : unresolved {}", x, op, y, t),
    | &Self::Not(x, ref t) =>
      write!(f, "= not %{} : {}", x, t),
    | &Self::Op1(op, x, Either::Right(primop), ref t) =>
      write!(f, "= {} %{} : {} {}", op, x, primop, t),
    | &Self::Op1(op, x, Either::Left(_), ref t) =>
      write!(f, "= {} %{} : unresolved {}", op, x, t),
    | &Self::Op2(op, x, y, Either::Right(primop), ref t) =>
      write!(f, "= %{} {} %{} : {} {}", x, op, y, primop, t),
    | &Self::Op2(op, x, y, Either::Left(_), ref t) =>
      write!(f, "= %{} {} %{} : unresolved {}", x, op, y, t),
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
