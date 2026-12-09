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
      === fun foo ===
      %0 LABEL 2 1 : [Var(999), Var(999)] [Var(999)]
      %1 = POP 0 : Var(999)
      %2 = POP 1 : Var(999)
      %3 = OP1 ^ %1 : bitnot.i64 Var(999)
      %4 = OP2 %3 - %2 : sub.i64 Var(999)
      %5 PUT 0 %4
      %6 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
