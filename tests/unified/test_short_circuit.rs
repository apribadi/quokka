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
      %4 COND %1 ==> %7 %5
      %5 LABEL 0 0
      %6 COND %2 ==> %7 %11
      %7 LABEL 0 1
      %8 = CONST-BOOL false
      %9 PUT 0 %8
      %10 RET
      %11 LABEL 0 1
      %12 PUT 0 %3
      %13 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_short_circuit_or() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      x || y || z
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 COND %1 ==> %5 %7
      %5 LABEL 0 0
      %6 COND %2 ==> %11 %7
      %7 LABEL 0 1
      %8 = CONST-BOOL true
      %9 PUT 0 %8
      %10 RET
      %11 LABEL 0 1
      %12 PUT 0 %3
      %13 RET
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
      %8 = CONST-BOOL false
      %9 PUT 0 %8
      %10 RET
      %11 LABEL 0 0
      %12 TAIL-CALL %2
  "#]].assert_eq(out.drain(..).as_ref());
}
