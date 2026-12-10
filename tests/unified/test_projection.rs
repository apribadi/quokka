use crate::prelude::*;

#[test]
fn test_projection() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      ; x.a.b[1].c-c-c(2, 3)
      x[1](2, 3)
    }
    ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun(Array[fun(i64, i64) -> '0]) -> '0
      %0 LABEL [Array[fun(i64, i64) -> '0]] [i64, i64]
      %1 = POP 0 : Array[fun(i64, i64) -> '0]
      %2 = CONST-I64 2 : i64
      %3 = CONST-I64 3 : i64
      %4 = CONST-I64 1 : i64
      %5 = %1 [ %4 ] : fun(i64, i64) -> '0
      %6 PUT 0 %2
      %7 PUT 1 %3
      %8 TAIL-CALL %5
  "#]].assert_eq(out.drain(..).as_ref());
}
