#[derive(Clone, Copy, Debug)]
pub enum Either<T, U> {
  Left(T),
  Right(U),
}

impl<T, U> Either<T, U> {
  pub fn map_left<V>(&self, f: impl FnOnce(&T) -> V) -> Either<V, U> where U: Copy {
    let Ok(x): Result<_, !> = self.try_map_left(|x| Ok(f(x)));
    x
  }

  pub fn try_map_left<V, E>(&self, f: impl FnOnce(&T) -> Result<V, E>) -> Result<Either<V, U>, E> where U: Copy {
    match self {
    | &Either::Left(ref x) => Ok(Either::Left(f(x)?)),
    | &Either::Right(x) => Ok(Either::Right(x)),
    }
  }
}
