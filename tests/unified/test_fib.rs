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
      %0 LABEL [Atom(I64)] []
      %1 = POP 0 : Atom(I64)
      %2 = CONST-I64 1 : Atom(I64)
      %3 = DEF-LOCAL %2 : Local Atom(I64)
      %4 = CONST-I64 0 : Atom(I64)
      %5 = DEF-LOCAL %4 : Local Atom(I64)
      %6 = DEF-LOCAL %1 : Local Atom(I64)
      %7 JUMP ==> %8
      %8 LABEL [] []
      %9 = [ %6 ] : Atom(I64)
      %10 = CONST-I64 0 : Atom(I64)
      %11 = CMP %9 == %10 : cmpeq.i64 Atom(Bool)
      %12 COND %11 ==> %17 %13
      %13 LABEL [] [Atom(I64)]
      %14 = [ %5 ] : Atom(I64)
      %15 PUT 0 %14
      %16 RET
      %17 LABEL [] []
      %18 = [ %3 ] : Atom(I64)
      %19 = [ %5 ] : Atom(I64)
      %20 = OP2 %18 + %19 : add.i64 Atom(I64)
      %21 = [ %5 ] : Atom(I64)
      %22 [ %3 ] <- %21
      %23 [ %5 ] <- %20
      %24 = [ %6 ] : Atom(I64)
      %25 = CONST-I64 1 : Atom(I64)
      %26 = OP2 %24 - %25 : sub.i64 Atom(I64)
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
      %0 LABEL [Atom(I64)] []
      %1 = POP 0 : Atom(I64)
      %2 = CONST-I64 1 : Atom(I64)
      %3 = DEF-LOCAL %2 : Local Atom(I64)
      %4 = CONST-I64 0 : Atom(I64)
      %5 = DEF-LOCAL %4 : Local Atom(I64)
      %6 = DEF-LOCAL %1 : Local Atom(I64)
      %7 JUMP ==> %8
      %8 LABEL [] []
      %9 = [ %6 ] : Atom(I64)
      %10 = CONST-I64 0 : Atom(I64)
      %11 = CMP %9 == %10 : cmpeq.i64 Atom(Bool)
      %12 COND %11 ==> %13 %25
      %13 LABEL [] []
      %14 = [ %3 ] : Atom(I64)
      %15 = [ %5 ] : Atom(I64)
      %16 = OP2 %14 + %15 : add.i64 Atom(I64)
      %17 = [ %5 ] : Atom(I64)
      %18 [ %3 ] <- %17
      %19 [ %5 ] <- %16
      %20 = [ %6 ] : Atom(I64)
      %21 = CONST-I64 1 : Atom(I64)
      %22 = OP2 %20 - %21 : sub.i64 Atom(I64)
      %23 [ %6 ] <- %22
      %24 JUMP ==> %8
      %25 LABEL [] [Atom(I64)]
      %26 = [ %5 ] : Atom(I64)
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
      %0 LABEL [Atom(I64), Atom(I64), Atom(I64)] []
      %1 = POP 0 : Atom(I64)
      %2 = POP 1 : Atom(I64)
      %3 = POP 2 : Atom(I64)
      %4 = CONST-I64 0 : Atom(I64)
      %5 = CMP %3 == %4 : cmpeq.i64 Atom(Bool)
      %6 COND %5 ==> %10 %7
      %7 LABEL [] [Atom(I64)]
      %8 PUT 0 %2
      %9 RET
      %10 LABEL [] [Atom(I64), Atom(I64), Atom(I64)]
      %11 = OP2 %1 + %2 : add.i64 Atom(I64)
      %12 = CONST-I64 1 : Atom(I64)
      %13 = OP2 %3 - %12 : sub.i64 Atom(I64)
      %14 = CONST aux : Var(999)
      %15 PUT 0 %2
      %16 PUT 1 %11
      %17 PUT 2 %13
      %18 TAIL-CALL %14
      === fun fib ===
      %19 LABEL [Var(999)] [Atom(I64), Atom(I64), Var(999)]
      %20 = POP 0 : Var(999)
      %21 = CONST-I64 1 : Atom(I64)
      %22 = CONST-I64 0 : Atom(I64)
      %23 = CONST aux : Var(999)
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
      %0 LABEL [Atom(I64)] []
      %1 = POP 0 : Atom(I64)
      %2 = CONST-I64 0 : Atom(I64)
      %3 = CMP %1 == %2 : cmpeq.i64 Atom(Bool)
      %4 COND %3 ==> %9 %5
      %5 LABEL [] [Atom(I64)]
      %6 = CONST-I64 0 : Atom(I64)
      %7 PUT 0 %6
      %8 RET
      %9 LABEL [] []
      %10 = CONST-I64 1 : Atom(I64)
      %11 = CMP %1 == %10 : cmpeq.i64 Atom(Bool)
      %12 COND %11 ==> %17 %13
      %13 LABEL [] [Atom(I64)]
      %14 = CONST-I64 1 : Atom(I64)
      %15 PUT 0 %14
      %16 RET
      %17 LABEL [] [Atom(I64)]
      %18 = CONST-I64 1 : Atom(I64)
      %19 = OP2 %1 - %18 : sub.i64 Atom(I64)
      %20 = CONST fib : Var(999)
      %21 PUT 0 %19
      %22 CALL %20 ==> %23
      %23 LABEL [Atom(I64)] [Atom(I64)]
      %24 = POP 0 : Atom(I64)
      %25 = CONST-I64 2 : Atom(I64)
      %26 = OP2 %1 - %25 : sub.i64 Atom(I64)
      %27 = CONST fib : Var(999)
      %28 PUT 0 %26
      %29 CALL %27 ==> %30
      %30 LABEL [Atom(I64)] [Atom(I64)]
      %31 = POP 0 : Atom(I64)
      %32 = OP2 %24 + %31 : add.i64 Atom(I64)
      %33 PUT 0 %32
      %34 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
