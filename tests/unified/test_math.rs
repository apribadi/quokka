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

    fun bar() {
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
      ; bar : fun() -> (f64, f64, f64, f64)
      %7 label [] [f64, f64, f64, f64]
      %8 = const-f64 1 : f64
      %9 = const-f64 1.25 : f64
      %10 = const-f64 1000 : f64
      %11 = const-f64 -0.00105 : f64
      %12 put 0 %8
      %13 put 1 %9
      %14 put 2 %10
      %15 put 3 %11
      %16 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
