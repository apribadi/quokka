pub mod ast;
pub mod compile_ast_to_hir;
pub mod either;
pub mod hir; // high-level intermediate representation - untyped
pub mod mir; // monomorphic (mid-level) intermediate representation
pub mod parse;
pub mod pir; // polymorphic intermediate representation - polymorphic
pub mod prelude;
// pub mod primop;
pub mod scan;
pub mod simplify_hir;
pub mod symbol;
pub mod token;
pub mod type_;
pub mod typecheck;
pub mod unionfind;

// TODO: implement tarjan's strongly connected components algorithm

