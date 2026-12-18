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
      ; foo : fun(i64, i64) -> (i64)
      %0 label [i64, i64] [i64]
      %1 = pop 0 : i64
      %2 = pop 1 : i64
      %3 = ^ %1 : bitnot.i64 i64
      %4 = %3 - %2 : sub.i64 i64
      %5 put 0 %4
      %6 ret
      ; bar : fun(f64) -> (f64)
      %7 label [f64] [f64]
      %8 = pop 0 : f64
      %9 = - %8 : neg.f64 f64
      %10 = const-f64 1 : f64
      %11 = %9 + %10 : add.f64 f64
      %12 put 0 %11
      %13 ret
      ; qux : fun() -> (f64, f64, f64, f64)
      %14 label [] [f64, f64, f64, f64]
      %15 = const-f64 1 : f64
      %16 = const-f64 1.25 : f64
      %17 = const-f64 1000 : f64
      %18 = const-f64 -0.00105 : f64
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
      ; twicef : fun(f64) -> (f64)
      %0 label [f64] [f64]
      %1 = pop 0 : f64
      %2 = %1 + %1 : add.f64 f64
      %3 put 0 %2
      %4 ret
      ; twicei : fun(i64) -> (i64)
      %5 label [i64] [i64]
      %6 = pop 0 : i64
      %7 = %6 + %6 : add.i64 i64
      %8 put 0 %7
      %9 ret
      ; foo : fun() -> (f64)
      %10 label [] [f64]
      %11 = const-f64 1 : f64
      %12 = instantiate «twicef» : fun(f64) -> (f64)
      %13 put 0 %11
      %14 tail-call %12
      ; bar : fun() -> (i64)
      %15 label [] [i64]
      %16 = const-i64 1 : i64
      %17 = instantiate «twicei» : fun(i64) -> (i64)
      %18 put 0 %16
      %19 tail-call %17
  "#]].assert_eq(out.drain(..).as_ref());
}
