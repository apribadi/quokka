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
      %0 LABEL [i64, i64] [i64]
      %1 = POP 0 : i64
      %2 = POP 1 : i64
      %3 = OP1 ^ %1 : bitnot.i64 i64
      %4 = OP2 %3 - %2 : sub.i64 i64
      %5 PUT 0 %4
      %6 RET
      ; bar : fun() -> (f64, f64, f64, f64)
      %7 LABEL [] [f64, f64, f64, f64]
      %8 = CONST-F64 1 : f64
      %9 = CONST-F64 1.25 : f64
      %10 = CONST-F64 1000 : f64
      %11 = CONST-F64 -0.00105 : f64
      %12 PUT 0 %8
      %13 PUT 1 %9
      %14 PUT 2 %10
      %15 PUT 3 %11
      %16 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
