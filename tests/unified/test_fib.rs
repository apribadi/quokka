use crate::prelude::*;

#[test]
fn test_fib_loop() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun fib(n) {
      let mut a = 1
      let mut b = 0
      let mut n = n
      loop {
        if (n == 0) { return b }
        let c = a + b
        a = b
        b = c
        n = n - 1
      }
    }
  ",
  );

  expect![[r#"
      === fun fib ===
      %0 LABEL 1 0
      %1 = POP 0
      %2 = CONST-I64 1
      %3 = DEF-LOCAL %2
      %4 = CONST-I64 0
      %5 = DEF-LOCAL %4
      %6 = DEF-LOCAL %1
      %7 JUMP ==> %8
      %8 LABEL 0 0
      %9 = [ %6 ]
      %10 = CONST-I64 0
      %11 = CMP %9 == %10
      %12 COND %11 ==> %17 %13
      %13 LABEL 0 1
      %14 = [ %5 ]
      %15 PUT 0 %14
      %16 RET
      %17 LABEL 0 0
      %18 = [ %3 ]
      %19 = [ %5 ]
      %20 = OP2 %18 + %19
      %21 = [ %5 ]
      %22 [ %3 ] <- %21
      %23 [ %5 ] <- %20
      %24 = [ %6 ]
      %25 = CONST-I64 1
      %26 = OP2 %24 - %25
      %27 [ %6 ] <- %26
      %28 JUMP ==> %8
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_fib_while() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun fib(n) {
      let mut a = 1
      let mut b = 0
      let mut n = n
      while (n != 0) {
        let c = a + b
        a = b
        b = c
        n = n - 1
      }
      b
    }
  ",
  );

  expect![[r#"
      === fun fib ===
      %0 LABEL 1 0
      %1 = POP 0
      %2 = CONST-I64 1
      %3 = DEF-LOCAL %2
      %4 = CONST-I64 0
      %5 = DEF-LOCAL %4
      %6 = DEF-LOCAL %1
      %7 JUMP ==> %8
      %8 LABEL 0 0
      %9 = [ %6 ]
      %10 = CONST-I64 0
      %11 = CMP %9 == %10
      %12 COND %11 ==> %13 %25
      %13 LABEL 0 0
      %14 = [ %3 ]
      %15 = [ %5 ]
      %16 = OP2 %14 + %15
      %17 = [ %5 ]
      %18 [ %3 ] <- %17
      %19 [ %5 ] <- %16
      %20 = [ %6 ]
      %21 = CONST-I64 1
      %22 = OP2 %20 - %21
      %23 [ %6 ] <- %22
      %24 JUMP ==> %8
      %25 LABEL 0 1
      %26 = [ %5 ]
      %27 PUT 0 %26
      %28 RET
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_fib_tailcall() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun aux(a, b, n) {
      if (n == 0) {
        b
      } else {
        aux(b, a + b, n - 1)
      }
    }

    fun fib(n) {
      aux(1, 0, n)
    }
  ",
  );

  expect![[r#"
      === fun aux ===
      %0 LABEL 3 0
      %1 = POP 0
      %2 = POP 1
      %3 = POP 2
      %4 = CONST-I64 0
      %5 = CMP %3 == %4
      %6 COND %5 ==> %10 %7
      %7 LABEL 0 1
      %8 PUT 0 %2
      %9 RET
      %10 LABEL 0 3
      %11 = OP2 %1 + %2
      %12 = CONST-I64 1
      %13 = OP2 %3 - %12
      %14 = CONST aux
      %15 PUT 0 %2
      %16 PUT 1 %11
      %17 PUT 2 %13
      %18 TAIL-CALL %14
      === fun fib ===
      %19 LABEL 1 3
      %20 = POP 0
      %21 = CONST-I64 1
      %22 = CONST-I64 0
      %23 = CONST aux
      %24 PUT 0 %21
      %25 PUT 1 %22
      %26 PUT 2 %20
      %27 TAIL-CALL %23
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_fib_call() {
  let mut out = String::new();

  test(
    &mut out,
    "
    ; TODO elif
    fun fib(n) {
      if (n == 0) {
        0
      } elif (n == 1) {
        1
      } else {
        fib(n - 1) + fib(n - 2)
      }
    }
  ",
  );

  expect![[r#"
      === fun fib ===
      %0 LABEL 1 0
      %1 = POP 0
      %2 = CONST-I64 0
      %3 = CMP %1 == %2
      %4 COND %3 ==> %9 %5
      %5 LABEL 0 1
      %6 = CONST-I64 0
      %7 PUT 0 %6
      %8 RET
      %9 LABEL 0 0
      %10 = CONST-I64 1
      %11 = CMP %1 == %10
      %12 COND %11 ==> %17 %13
      %13 LABEL 0 1
      %14 = CONST-I64 1
      %15 PUT 0 %14
      %16 RET
      %17 LABEL 0 1
      %18 = CONST-I64 1
      %19 = OP2 %1 - %18
      %20 = CONST fib
      %21 PUT 0 %19
      %22 CALL %20 ==> %23
      %23 LABEL 1 1
      %24 = POP 0
      %25 = CONST-I64 2
      %26 = OP2 %1 - %25
      %27 = CONST fib
      %28 PUT 0 %26
      %29 CALL %27 ==> %30
      %30 LABEL 1 1
      %31 = POP 0
      %32 = OP2 %24 + %31
      %33 PUT 0 %32
      %34 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
