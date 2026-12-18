use crate::prelude::*;

#[test]
fn test_short_circuit_and() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      x && y && z
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool, bool) -> (bool)
      %0 label [bool, bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 = pop 2 : bool
      %4 cond %1 ==> %7 %5
      %5 label [] []
      %6 cond %2 ==> %7 %11
      %7 label [] [bool]
      %8 = const.bool false : bool
      %9 put 0 %8
      %10 ret
      %11 label [] [bool]
      %12 put 0 %3
      %13 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_short_circuit_or() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      x || y || z
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool, bool) -> (bool)
      %0 label [bool, bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 = pop 2 : bool
      %4 cond %1 ==> %5 %7
      %5 label [] []
      %6 cond %2 ==> %11 %7
      %7 label [] [bool]
      %8 = const.bool true : bool
      %9 put 0 %8
      %10 ret
      %11 label [] [bool]
      %12 put 0 %3
      %13 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_short_circuit_tail() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(f, g, h) {
      f() && g() && h()
    }
  ",
  );

  expect![[r#"
      ; foo : fun(fun() -> (bool), fun() -> (bool), fun() -> (bool)) -> (bool)
      %0 label [fun() -> (bool), fun() -> (bool), fun() -> (bool)] []
      %1 = pop 0 : fun() -> (bool)
      %2 = pop 1 : fun() -> (bool)
      %3 = pop 2 : fun() -> (bool)
      %4 call %1 ==> %5
      %5 label [bool] []
      %6 = pop 0 : bool
      %7 cond %6 ==> %13 %8
      %8 label [] []
      %9 call %2 ==> %10
      %10 label [bool] []
      %11 = pop 0 : bool
      %12 cond %11 ==> %13 %17
      %13 label [] [bool]
      %14 = const.bool false : bool
      %15 put 0 %14
      %16 ret
      %17 label [] []
      %18 tail-call %3
  "#]].assert_eq(out.drain(..).as_ref());
}
