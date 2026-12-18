pub(crate) use std::fmt::Write as _;
pub(crate) use expect_test::expect;

pub(crate) fn test(out: &mut impl std::fmt::Write, source: &str) {
  let module = quokka::parse::parse(source.as_bytes());
  let module = quokka::compile_ast_to_hir::compile(&module);
  let module = quokka::simplify_hir::simplify(module);

  if let Ok((globals, insts)) = quokka::typecheck::typecheck(&module) {
    for f in module.funs.iter() {
      if let Some(name) = f.name {
        write!(out, "; {} : {}\n", name, globals[&name]);
        for i in f.pos .. f.pos + f.len {
          write!(out, "%{} {}\n", i, &insts[i]);
        }
      }
    }
  }
}
