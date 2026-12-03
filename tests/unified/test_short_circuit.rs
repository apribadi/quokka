use crate::prelude::*;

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
fn test_short_circuit_tail() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(f, g, h) {
      f() && g() && h()
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 CALL %1 ==> %5
      %5 LABEL 1 0
      %6 = POP 0
      %7 COND %6 ==> %13 %8
      %8 LABEL 0 0
      %9 CALL %2 ==> %10
      %10 LABEL 1 0
      %11 = POP 0
      %12 COND %11 ==> %13 %17
      %13 LABEL 0 1
      %14 = CONST-BOOL false
      %15 PUT 0 %14
      %16 RET
      %17 LABEL 0 0
      %18 TAIL-CALL %3
  "#]].assert_eq(out.drain(..).as_ref());
}
