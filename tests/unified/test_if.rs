use crate::prelude::*;

#[test]
fn test_if() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      let a =
        if (x) {
          1
        } elif (y) {
          2
        } elif (z) {
          3
        } else {
          4
        }
      return a + 5
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool, bool) -> (i64)
      %0 label [bool, bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 = pop 2 : bool
      %4 cond %1 ==> %9 %5
      %5 label [] [i64]
      %6 = const-i64 1 : i64
      %7 put 0 %6
      %8 jump ==> %25
      %9 label [] []
      %10 cond %2 ==> %15 %11
      %11 label [] [i64]
      %12 = const-i64 2 : i64
      %13 put 0 %12
      %14 jump ==> %25
      %15 label [] []
      %16 cond %3 ==> %21 %17
      %17 label [] [i64]
      %18 = const-i64 3 : i64
      %19 put 0 %18
      %20 jump ==> %25
      %21 label [] [i64]
      %22 = const-i64 4 : i64
      %23 put 0 %22
      %24 jump ==> %25
      %25 label [i64] [i64]
      %26 = pop 0 : i64
      %27 = const-i64 5 : i64
      %28 = %26 + %27 : add.i64 i64
      %29 put 0 %28
      %30 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_short_circuit_and() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      if (x && y && z) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool, bool) -> (i64)
      %0 label [bool, bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 = pop 2 : bool
      %4 cond %1 ==> %13 %5
      %5 label [] []
      %6 cond %2 ==> %13 %7
      %7 label [] []
      %8 cond %3 ==> %13 %9
      %9 label [] [i64]
      %10 = const-i64 1 : i64
      %11 put 0 %10
      %12 ret
      %13 label [] [i64]
      %14 = const-i64 2 : i64
      %15 put 0 %14
      %16 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_short_circuit_or() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      if (x || y || z) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool, bool) -> (i64)
      %0 label [bool, bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 = pop 2 : bool
      %4 cond %1 ==> %5 %9
      %5 label [] []
      %6 cond %2 ==> %7 %9
      %7 label [] []
      %8 cond %3 ==> %13 %9
      %9 label [] [i64]
      %10 = const-i64 1 : i64
      %11 put 0 %10
      %12 ret
      %13 label [] [i64]
      %14 = const-i64 2 : i64
      %15 put 0 %14
      %16 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_const() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo() {
      if (true) {
        1
      } else {
        2
      }
    }
    fun bar() {
      if (false) {
        1
      } elif (false) {
        2
      } elif (true) {
        3
      } else {
        4
      }
    }
    ",
  );

  expect![[r#"
      ; foo : fun() -> (i64)
      %0 label [] [i64]
      %1 = const-i64 1 : i64
      %2 put 0 %1
      %3 ret
      ; bar : fun() -> (i64)
      %4 label [] [i64]
      %5 = const-i64 3 : i64
      %6 put 0 %5
      %7 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_not() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      if (! x) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool) -> (i64)
      %0 label [bool] []
      %1 = pop 0 : bool
      %2 cond %1 ==> %3 %7
      %3 label [] [i64]
      %4 = const-i64 1 : i64
      %5 put 0 %4
      %6 ret
      %7 label [] [i64]
      %8 = const-i64 2 : i64
      %9 put 0 %8
      %10 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_simplify() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y) {
      if (! (! x && ! y)) {
        1
      } else {
        2
      }
    }

    fun bar(x) {
      if (true && x) {
        1
      } else {
        2
      }
    }

    fun baz(x) {
      if (false || x) {
        1
      } else {
        2
      }
    }

    fun qux(x) {
      if (false && x) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      ; foo : fun(bool, bool) -> (i64)
      %0 label [bool, bool] []
      %1 = pop 0 : bool
      %2 = pop 1 : bool
      %3 cond %1 ==> %4 %6
      %4 label [] []
      %5 cond %2 ==> %10 %6
      %6 label [] [i64]
      %7 = const-i64 1 : i64
      %8 put 0 %7
      %9 ret
      %10 label [] [i64]
      %11 = const-i64 2 : i64
      %12 put 0 %11
      %13 ret
      ; bar : fun(bool) -> (i64)
      %14 label [bool] []
      %15 = pop 0 : bool
      %16 cond %15 ==> %21 %17
      %17 label [] [i64]
      %18 = const-i64 1 : i64
      %19 put 0 %18
      %20 ret
      %21 label [] [i64]
      %22 = const-i64 2 : i64
      %23 put 0 %22
      %24 ret
      ; baz : fun(bool) -> (i64)
      %25 label [bool] []
      %26 = pop 0 : bool
      %27 cond %26 ==> %32 %28
      %28 label [] [i64]
      %29 = const-i64 1 : i64
      %30 put 0 %29
      %31 ret
      %32 label [] [i64]
      %33 = const-i64 2 : i64
      %34 put 0 %33
      %35 ret
      ; qux : ∀ '0 . fun('0) -> (i64)
      %36 label ['0] [i64]
      %37 = pop 0 : '0
      %38 = const-i64 2 : i64
      %39 put 0 %38
      %40 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
