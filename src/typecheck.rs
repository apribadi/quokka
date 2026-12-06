use crate::prelude::*;
use crate::ssa_0 as ssa;

pub fn typecheck(module: ssa::Module) -> Result<(), TypeError> {
  Err(TypeError::Error)
}

pub enum TypeError {
  Error
}
