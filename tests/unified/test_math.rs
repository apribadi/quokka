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

    fun qux() {
      1., 1.25, +1e3, -1.05e-3
    }
    ",
  );

  expect![[r#"
      ; foo : fun(int64, int64) -> (int64)
      %0 label [int64, int64] [int64]
      %1 = pop 0 : int64
      %2 = pop 1 : int64
      %3 = ^ %1 : bitnot.int64 int64
      %4 = %3 - %2 : sub.int64 int64
      %5 put 0 %4
      %6 ret
      ; bar : fun(float64) -> (float64)
      %7 label [float64] [float64]
      %8 = pop 0 : float64
      %9 = - %8 : neg.float64 float64
      %10 = const-float64 1 : float64
      %11 = %9 + %10 : add.float64 float64
      %12 put 0 %11
      %13 ret
      ; qux : fun() -> (float64, float64, float64, float64)
      %14 label [] [float64, float64, float64, float64]
      %15 = const-float64 1 : float64
      %16 = const-float64 1.25 : float64
      %17 = const-float64 1000 : float64
      %18 = const-float64 -0.00105 : float64
      %19 put 0 %15
      %20 put 1 %16
      %21 put 2 %17
      %22 put 3 %18
      %23 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_math_inference() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun twicef(x) {
      x + x
    }

    fun twicei(x) {
      x + x
    }

    fun foo() {
      twicef(1.0)
    }

    fun bar() {
      twicei(1)
    }
    ",
  );

  expect![[r#"
      ; twicef : fun(float64) -> (float64)
      %0 label [float64] [float64]
      %1 = pop 0 : float64
      %2 = %1 + %1 : add.float64 float64
      %3 put 0 %2
      %4 ret
      ; twicei : fun(int64) -> (int64)
      %5 label [int64] [int64]
      %6 = pop 0 : int64
      %7 = %6 + %6 : add.int64 int64
      %8 put 0 %7
      %9 ret
      ; foo : fun() -> (float64)
      %10 label [] [float64]
      %11 = const-float64 1 : float64
      %12 = instantiate «twicef» : fun(float64) -> (float64)
      %13 put 0 %11
      %14 tail-call %12
      ; bar : fun() -> (int64)
      %15 label [] [int64]
      %16 = const-int64 1 : int64
      %17 = instantiate «twicei» : fun(int64) -> (int64)
      %18 put 0 %16
      %19 tail-call %17
  "#]].assert_eq(out.drain(..).as_ref());
}
