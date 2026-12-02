#![allow(unused_must_use)]

use crate::util::test;
use expect_test::expect;

#[test]
fn test_short_circuit_and() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      x && y && z
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 COND %1 ==> %5 %9
      %5 LABEL 0 1
      %6 = false
      %7 PUT 0 %6
      %8 JUMP ==> %12
      %9 LABEL 0 1
      %10 PUT 0 %2
      %11 JUMP ==> %12
      %12 LABEL 1 0
      %13 = POP 0
      %14 COND %13 ==> %15 %19
      %15 LABEL 0 1
      %16 = false
      %17 PUT 0 %16
      %18 RET
      %19 LABEL 0 1
      %20 PUT 0 %3
      %21 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_tail() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(f, g) {
      f() && g()
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 2 0
      %1 = POP 0
      %2 = POP 1
      %3 CALL %1 ==> %4
      %4 LABEL 1 0
      %5 = POP 0
      %6 COND %5 ==> %7 %11
      %7 LABEL 0 1
      %8 = false
      %9 PUT 0 %8
      %10 RET
      %11 LABEL 0 0
      %12 TAIL-CALL %2
  "#]].assert_eq(out.drain(..).as_ref());
}
