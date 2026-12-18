use crate::prelude::*;

#[test]
fn test_math_ops() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y) {
      ^ x - y
    }

    fun bar(x) {
      - x + 1.0
    }
    ",
  );

  expect![[r#"
      ; foo : fun(int64, int64) -> (int64)
      %0 label [int64, int64] [int64]
      %1 = pop 0 : int64
      %2 = pop 1 : int64
      %3 = bitnot.int64 %1 : int64
      %4 = sub.int64 %3 %2 : int64
      %5 put 0 %4
      %6 ret
      ; bar : fun(float64) -> (float64)
      %7 label [float64] [float64]
      %8 = pop 0 : float64
      %9 = neg.float64 %8 : float64
      %10 = const.float64 1 : float64
      %11 = add.float64 %9 %10 : float64
      %12 put 0 %11
      %13 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_math_inference() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      x + x
    }

    fun bar(x) {
      x + x
    }

    fun baz() {
      foo(1.0)
    }

    fun qux() {
      bar(1)
    }
    ",
  );

  expect![[r#"
      ; foo : fun(float64) -> (float64)
      %0 label [float64] [float64]
      %1 = pop 0 : float64
      %2 = add.float64 %1 %1 : float64
      %3 put 0 %2
      %4 ret
      ; bar : fun(int64) -> (int64)
      %5 label [int64] [int64]
      %6 = pop 0 : int64
      %7 = add.int64 %6 %6 : int64
      %8 put 0 %7
      %9 ret
      ; baz : fun() -> (float64)
      %10 label [] [float64]
      %11 = const.float64 1 : float64
      %12 = instantiate «foo» : fun(float64) -> (float64)
      %13 put 0 %11
      %14 tail-call %12
      ; qux : fun() -> (int64)
      %15 label [] [int64]
      %16 = const.int64 1 : int64
      %17 = instantiate «bar» : fun(int64) -> (int64)
      %18 put 0 %16
      %19 tail-call %17
  "#]].assert_eq(out.drain(..).as_ref());

  test(
    &mut out,
    "
    fun foo(x, y) {
      if (x >= y) { x } else { y }
    }

    fun bar(x, y) {
      if (x >= y) { x } else { y }
    }

    fun baz(x) {
      foo(x, 0.0)
    }

    fun qux(x) {
      bar(x, 0)
    }
    ",
  );

  expect![[r#"
      ; foo : fun(float64, float64) -> (float64)
      %0 label [float64, float64] []
      %1 = pop 0 : float64
      %2 = pop 1 : float64
      %3 = cmple.float64 %2 %1 : bool
      %4 cond %3 ==> %8 %5
      %5 label [] [float64]
      %6 put 0 %1
      %7 ret
      %8 label [] [float64]
      %9 put 0 %2
      %10 ret
      ; bar : fun(int64, int64) -> (int64)
      %11 label [int64, int64] []
      %12 = pop 0 : int64
      %13 = pop 1 : int64
      %14 = cmple.int64 %13 %12 : bool
      %15 cond %14 ==> %19 %16
      %16 label [] [int64]
      %17 put 0 %12
      %18 ret
      %19 label [] [int64]
      %20 put 0 %13
      %21 ret
      ; baz : fun(float64) -> (float64)
      %22 label [float64] [float64, float64]
      %23 = pop 0 : float64
      %24 = const.float64 0 : float64
      %25 = instantiate «foo» : fun(float64, float64) -> (float64)
      %26 put 0 %23
      %27 put 1 %24
      %28 tail-call %25
      ; qux : fun(int64) -> (int64)
      %29 label [int64] [int64, int64]
      %30 = pop 0 : int64
      %31 = const.int64 0 : int64
      %32 = instantiate «bar» : fun(int64, int64) -> (int64)
      %33 put 0 %30
      %34 put 1 %31
      %35 tail-call %32
  "#]].assert_eq(out.drain(..).as_ref());
}
