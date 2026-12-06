use crate::prelude::*;

#[test]
fn test_if() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      let a =
        if (x) {
          1
        } elif (y) {
          2
        } elif (z) {
          3
        } else {
          4
        }
      return a + 5
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 COND %1 ==> %9 %5
      %5 LABEL 0 1
      %6 = CONST-I64 1
      %7 PUT 0 %6
      %8 JUMP ==> %25
      %9 LABEL 0 0
      %10 COND %2 ==> %15 %11
      %11 LABEL 0 1
      %12 = CONST-I64 2
      %13 PUT 0 %12
      %14 JUMP ==> %25
      %15 LABEL 0 0
      %16 COND %3 ==> %21 %17
      %17 LABEL 0 1
      %18 = CONST-I64 3
      %19 PUT 0 %18
      %20 JUMP ==> %25
      %21 LABEL 0 1
      %22 = CONST-I64 4
      %23 PUT 0 %22
      %24 JUMP ==> %25
      %25 LABEL 1 1
      %26 = POP 0
      %27 = CONST-I64 5
      %28 = OP2 %26 + %27
      %29 PUT 0 %28
      %30 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_short_circuit_and() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      if (x && y && z) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 COND %1 ==> %13 %5
      %5 LABEL 0 0
      %6 COND %2 ==> %13 %7
      %7 LABEL 0 0
      %8 COND %3 ==> %13 %9
      %9 LABEL 0 1
      %10 = CONST-I64 1
      %11 PUT 0 %10
      %12 RET
      %13 LABEL 0 1
      %14 = CONST-I64 2
      %15 PUT 0 %14
      %16 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_short_circuit_or() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y, z) {
      if (x || y || z) {
        1
      } else {
        2
      }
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
      %5 LABEL 0 0
      %6 COND %2 ==> %7 %9
      %7 LABEL 0 0
      %8 COND %3 ==> %13 %9
      %9 LABEL 0 1
      %10 = CONST-I64 1
      %11 PUT 0 %10
      %12 RET
      %13 LABEL 0 1
      %14 = CONST-I64 2
      %15 PUT 0 %14
      %16 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_const() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo() {
      if (true) {
        1
      } else {
        2
      }
    }
    fun bar() {
      if (false) {
        1
      } elif (false) {
        2
      } elif (true) {
        3
      } else {
        4
      }
    }
    ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 0 0
      %1 = CONST-I64 1
      %2 PUT 0 %1
      %3 RET
      === fun bar ===
      %4 LABEL 0 0
      %5 = CONST-I64 4
      %6 PUT 0 %5
      %7 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_not() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      if (! x) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 1 0
      %1 = POP 0
      %2 COND %1 ==> %3 %7
      %3 LABEL 0 1
      %4 = CONST-I64 1
      %5 PUT 0 %4
      %6 RET
      %7 LABEL 0 1
      %8 = CONST-I64 2
      %9 PUT 0 %8
      %10 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_if_simplify() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y) {
      if (! (! x && ! y)) {
        1
      } else {
        2
      }
    }

    fun bar(x) {
      if (true && x) {
        1
      } else {
        2
      }
    }

    fun baz(x) {
      if (false || x) {
        1
      } else {
        2
      }
    }

    fun qux(x) {
      if (false && x) {
        1
      } else {
        2
      }
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL 2 0
      %1 = POP 0
      %2 = POP 1
      %3 COND %1 ==> %4 %6
      %4 LABEL 0 0
      %5 COND %2 ==> %10 %6
      %6 LABEL 0 1
      %7 = CONST-I64 1
      %8 PUT 0 %7
      %9 RET
      %10 LABEL 0 1
      %11 = CONST-I64 2
      %12 PUT 0 %11
      %13 RET
      === fun bar ===
      %14 LABEL 1 0
      %15 = POP 0
      %16 COND %15 ==> %21 %17
      %17 LABEL 0 1
      %18 = CONST-I64 1
      %19 PUT 0 %18
      %20 RET
      %21 LABEL 0 1
      %22 = CONST-I64 2
      %23 PUT 0 %22
      %24 RET
      === fun baz ===
      %25 LABEL 1 0
      %26 = POP 0
      %27 COND %26 ==> %32 %28
      %28 LABEL 0 1
      %29 = CONST-I64 1
      %30 PUT 0 %29
      %31 RET
      %32 LABEL 0 1
      %33 = CONST-I64 2
      %34 PUT 0 %33
      %35 RET
      === fun qux ===
      %36 LABEL 1 0
      %37 = POP 0
      %38 = CONST-I64 2
      %39 PUT 0 %38
      %40 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
