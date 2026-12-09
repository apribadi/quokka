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
      %0 LABEL [Atom(I64), Atom(I64)] [Atom(I64)]
      %1 = POP 0 : Atom(I64)
      %2 = POP 1 : Atom(I64)
      %3 = OP1 ^ %1 : bitnot.i64 Atom(I64)
      %4 = OP2 %3 - %2 : sub.i64 Atom(I64)
      %5 PUT 0 %4
      %6 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
