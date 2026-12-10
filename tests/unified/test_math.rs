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
  "#]].assert_eq(out.drain(..).as_ref());
}
