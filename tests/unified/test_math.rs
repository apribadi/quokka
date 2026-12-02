#![allow(unused_must_use)]

use crate::util::test;
use expect_test::expect;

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
      %0 LABEL 2 1
      %1 = POP 0
      %2 = POP 1
      %3 = OP1 ^ %1
      %4 = OP2 %3 - %2
      %5 PUT 0 %4
      %6 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
