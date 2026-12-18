#![allow(unused)]

pub(crate) use hashbrown::hash_map::Entry::*;
pub(crate) use hashbrown::hash_map::Entry;
pub(crate) use hashbrown::hash_map::HashMap;
pub(crate) use hashbrown::hash_set::HashSet;
pub(crate) use std::debug_assert_matches;
pub(crate) use std::fmt::Debug;
pub(crate) use std::fmt::Display;
pub(crate) use std::fmt::Formatter;
pub(crate) use std::fmt::Write;
pub(crate) use std::iter::zip;
pub(crate) use std::mem::replace;
pub(crate) use std::mem::swap;
pub(crate) use std::num::NonZeroU64;
pub(crate) use std::str::FromStr;

pub(crate) trait PopList<T> {
  fn pop_list(&mut self, _: usize) -> impl Iterator<Item = T> + '_;
}

impl<T> PopList<T> for Vec<T> {
  fn pop_list(&mut self, n: usize) -> impl Iterator<Item = T> + '_ {
    let m = self.len();
    self.drain(m - n .. m)
  }
}

pub(crate) trait Emit<T> {
  fn emit(&mut self, _: T) -> usize;
}

impl<T> Emit<T> for Vec<T> {
  fn emit(&mut self, value: T) -> usize {
    let i = self.len();
    self.push(value);
    i
  }
}

pub(crate) mod list {
  pub(crate) fn init<T>(n: usize, f: impl FnMut(usize) -> T) -> Box<[T]> {
    (0 .. n).map(f).collect()
  }

  pub(crate) fn map<T, U>(
      x: impl IntoIterator<Item = T>,
      f: impl FnMut(T) -> U
    ) -> Box<[U]>
  {
    x.into_iter().map(f).collect()
  }

  pub(crate) fn try_map<T, U, E>(
      x: impl IntoIterator<Item = T>,
      f: impl FnMut(T) -> Result<U, E>
    ) -> Result<Box<[U]>, E>
  {
    let mut y = Vec::new();
    let mut f = f;
    for t in x { y.push(f(t)?); }
    Ok(y.into_boxed_slice())
  }
}

fn format_comma_list<T: Display>(
    f: &mut Formatter<'_>,
    x: impl IntoIterator<Item = T>
  ) -> std::fmt::Result
{
  let mut x = x.into_iter();
  if let Some(y) = x.next() {
    write!(f, "{}", y)?;
    for y in x {
      write!(f, ", {}", y)?;
    }
  }
  Ok(())
}

pub(crate) struct CommaSeparatedList<T>(pub T)
where
  T: Copy + IntoIterator<Item: Display>;

impl<T> Display for CommaSeparatedList<T>
where
  T: Copy + IntoIterator<Item: Display>
{
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    format_comma_list(f, self.0)
  }
}


#[derive(Clone, Copy, Debug)]
pub enum Either<T, U> {
  Left(T),
  Right(U),
}

impl<T, U> Either<T, U> {
  pub fn map_left<V>(&self, f: impl FnMut(&T) -> V) -> Either<V, U> where U: Copy {
    let mut f = f;
    let Ok(x): Result<_, !> = self.try_map_left(|x| Ok(f(x)));
    x
    /*
    match self {
    | &Either::Left(ref x) => Either::Left(f(x)),
    | &Either::Right(x) => Either::Right(x),
    }
    */
  }

  pub fn try_map_left<V, E>(&self, f: impl FnMut(&T) -> Result<V, E>) -> Result<Either<V, U>, E> where U: Copy {
    let mut f = f;
    match self {
    | &Either::Left(ref x) => Ok(Either::Left(f(x)?)),
    | &Either::Right(x) => Ok(Either::Right(x)),
    }
  }
}
