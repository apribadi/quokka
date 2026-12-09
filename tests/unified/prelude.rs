pub(crate) use std::fmt::Write as _;
pub(crate) use expect_test::expect;

pub(crate) fn test(out: &mut impl std::fmt::Write, source: &str) {
  let module = quokka::parser::parse(source.as_bytes());
  let module = quokka::compile_0::compile(&module);
  let module = quokka::simplify_0::simplify(module);
  let typing = quokka::typecheck::typecheck(&module);
  dump(out, &module, &typing);
}

fn dump(
    out: &mut impl std::fmt::Write,
    module: &quokka::ssa_0::Module,
    typing:
      &Result<
        Box<[quokka::typecheck::InstTyped<quokka::type_::Type>]>,
        quokka::typecheck::TypeError
      >,
  )
{
  if let Ok(typing) = typing {
    for f in module.funs.iter() {
      if let Some(s) = f.name {
        write!(out, "=== fun {} ===\n", s);
        for i in f.pos .. f.pos + f.len {
          // let inst = module.code[i];
          // write!(out, "%{} {}{}\n", i, inst, &typing[i]);
          // w
          write!(out, "%{} {}\n", i, &typing[i]);
        }
      }
    }
  }
}

/*
match inst {
  | quokka::ssa_0::Inst::Fail
  | quokka::ssa_0::Inst::SetOut(..)
  | quokka::ssa_0::Inst::Goto(..)
  | quokka::ssa_0::Inst::Cond(..)
  | quokka::ssa_0::Inst::Ret
  | quokka::ssa_0::Inst::Call(..)
  | quokka::ssa_0::Inst::TailCall(..)
  | quokka::ssa_0::Inst::SetField(..)
  | quokka::ssa_0::Inst::SetIndex(..)
  | quokka::ssa_0::Inst::SetLocal(..) =>
    write!(out, "%{} {}\n", i, inst).unwrap(),
  | quokka::ssa_0::Inst::Get(..)
  | quokka::ssa_0::Inst::Const(..)
  | quokka::ssa_0::Inst::ConstBool(..)
  | quokka::ssa_0::Inst::ConstInt(..)
  | quokka::ssa_0::Inst::Field(..)
  | quokka::ssa_0::Inst::Index(..)
  | quokka::ssa_0::Inst::GetLocal(..)
  | quokka::ssa_0::Inst::Op1(..)
  | quokka::ssa_0::Inst::Op2(..) => {
    let x = lilac::typeid::TypeId(i);
    write!(out, "%{} {} : {}\n", i, inst, solver.resolve_value_type(x).unwrap()).unwrap();
  }
  | quokka::ssa_0::Inst::Local(..) => {
    let x = lilac::typeid::TypeId(i);
    write!(out, "%{} {} : Local {}\n", i, inst, solver.resolve_value_type(x).unwrap()).unwrap();
  }
  | quokka::ssa_0::Inst::Label(_) => {
    let x = solver.resolve_tuple_type(lilac::typeid::TypeId(i)).unwrap();
    write!(out, "%{} {} : {}\n", i, inst, x).unwrap();
  }
}
*/

/*
pub(crate) fn dump(out: &mut impl std::fmt::Write, source: &str) {
  let module = quokka::parser::parse(source.as_bytes());
  write!(out, "{:#?}\n", module);
}
*/
