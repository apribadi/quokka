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
      %0 LABEL [bool, bool, bool] []
      %1 = POP 0 : bool
      %2 = POP 1 : bool
      %3 = POP 2 : bool
      %4 COND %1 ==> %7 %5
      %5 LABEL [] []
      %6 COND %2 ==> %7 %11
      %7 LABEL [] [bool]
      %8 = CONST-BOOL false : bool
      %9 PUT 0 %8
      %10 RET
      %11 LABEL [] [bool]
      %12 PUT 0 %3
      %13 RET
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
      %0 LABEL [bool, bool, bool] []
      %1 = POP 0 : bool
      %2 = POP 1 : bool
      %3 = POP 2 : bool
      %4 COND %1 ==> %5 %7
      %5 LABEL [] []
      %6 COND %2 ==> %11 %7
      %7 LABEL [] [bool]
      %8 = CONST-BOOL true : bool
      %9 PUT 0 %8
      %10 RET
      %11 LABEL [] [bool]
      %12 PUT 0 %3
      %13 RET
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
      %0 LABEL [fun() -> (bool), fun() -> (bool), fun() -> (bool)] []
      %1 = POP 0 : fun() -> (bool)
      %2 = POP 1 : fun() -> (bool)
      %3 = POP 2 : fun() -> (bool)
      %4 CALL %1 ==> %5
      %5 LABEL [bool] []
      %6 = POP 0 : bool
      %7 COND %6 ==> %13 %8
      %8 LABEL [] []
      %9 CALL %2 ==> %10
      %10 LABEL [bool] []
      %11 = POP 0 : bool
      %12 COND %11 ==> %13 %17
      %13 LABEL [] [bool]
      %14 = CONST-BOOL false : bool
      %15 PUT 0 %14
      %16 RET
      %17 LABEL [] []
      %18 TAIL-CALL %3
  "#]].assert_eq(out.drain(..).as_ref());
}
