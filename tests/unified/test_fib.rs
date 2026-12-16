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
      ; fib : fun(i64) -> (i64)
      %0 label [i64] []
      %1 = pop 0 : i64
      %2 = const-i64 1 : i64
      %3 = def-local %2 : Local i64
      %4 = const-i64 0 : i64
      %5 = def-local %4 : Local i64
      %6 = def-local %1 : Local i64
      %7 jump ==> %8
      %8 label [] []
      %9 = [ %6 ] : i64
      %10 = const-i64 0 : i64
      %11 = %9 == %10 : cmpeq.i64 bool
      %12 cond %11 ==> %17 %13
      %13 label [] [i64]
      %14 = [ %5 ] : i64
      %15 put 0 %14
      %16 ret
      %17 label [] []
      %18 = [ %3 ] : i64
      %19 = [ %5 ] : i64
      %20 = %18 + %19 : add.i64 i64
      %21 = [ %5 ] : i64
      %22 [ %3 ] <- %21
      %23 [ %5 ] <- %20
      %24 = [ %6 ] : i64
      %25 = const-i64 1 : i64
      %26 = %24 - %25 : sub.i64 i64
      %27 [ %6 ] <- %26
      %28 jump ==> %8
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
      ; fib : fun(i64) -> (i64)
      %0 label [i64] []
      %1 = pop 0 : i64
      %2 = const-i64 1 : i64
      %3 = def-local %2 : Local i64
      %4 = const-i64 0 : i64
      %5 = def-local %4 : Local i64
      %6 = def-local %1 : Local i64
      %7 jump ==> %8
      %8 label [] []
      %9 = [ %6 ] : i64
      %10 = const-i64 0 : i64
      %11 = %9 == %10 : cmpeq.i64 bool
      %12 cond %11 ==> %13 %25
      %13 label [] []
      %14 = [ %3 ] : i64
      %15 = [ %5 ] : i64
      %16 = %14 + %15 : add.i64 i64
      %17 = [ %5 ] : i64
      %18 [ %3 ] <- %17
      %19 [ %5 ] <- %16
      %20 = [ %6 ] : i64
      %21 = const-i64 1 : i64
      %22 = %20 - %21 : sub.i64 i64
      %23 [ %6 ] <- %22
      %24 jump ==> %8
      %25 label [] [i64]
      %26 = [ %5 ] : i64
      %27 put 0 %26
      %28 ret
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
      ; aux : fun(i64, i64, i64) -> (i64)
      %0 label [i64, i64, i64] []
      %1 = pop 0 : i64
      %2 = pop 1 : i64
      %3 = pop 2 : i64
      %4 = const-i64 0 : i64
      %5 = %3 == %4 : cmpeq.i64 bool
      %6 cond %5 ==> %10 %7
      %7 label [] [i64]
      %8 put 0 %2
      %9 ret
      %10 label [] [i64, i64, i64]
      %11 = %1 + %2 : add.i64 i64
      %12 = const-i64 1 : i64
      %13 = %3 - %12 : sub.i64 i64
      %14 = instantiate «aux» : fun(i64, i64, i64) -> (i64)
      %15 put 0 %2
      %16 put 1 %11
      %17 put 2 %13
      %18 tail-call %14
      ; fib : fun(i64) -> (i64)
      %19 label [i64] [i64, i64, i64]
      %20 = pop 0 : i64
      %21 = const-i64 1 : i64
      %22 = const-i64 0 : i64
      %23 = instantiate «aux» : fun(i64, i64, i64) -> (i64)
      %24 put 0 %21
      %25 put 1 %22
      %26 put 2 %20
      %27 tail-call %23
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_fib_call() {
  let mut out = String::new();

  test(
    &mut out,
    "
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
      ; fib : fun(i64) -> (i64)
      %0 label [i64] []
      %1 = pop 0 : i64
      %2 = const-i64 0 : i64
      %3 = %1 == %2 : cmpeq.i64 bool
      %4 cond %3 ==> %9 %5
      %5 label [] [i64]
      %6 = const-i64 0 : i64
      %7 put 0 %6
      %8 ret
      %9 label [] []
      %10 = const-i64 1 : i64
      %11 = %1 == %10 : cmpeq.i64 bool
      %12 cond %11 ==> %17 %13
      %13 label [] [i64]
      %14 = const-i64 1 : i64
      %15 put 0 %14
      %16 ret
      %17 label [] [i64]
      %18 = const-i64 1 : i64
      %19 = %1 - %18 : sub.i64 i64
      %20 = instantiate «fib» : fun(i64) -> (i64)
      %21 put 0 %19
      %22 call %20 ==> %23
      %23 label [i64] [i64]
      %24 = pop 0 : i64
      %25 = const-i64 2 : i64
      %26 = %1 - %25 : sub.i64 i64
      %27 = instantiate «fib» : fun(i64) -> (i64)
      %28 put 0 %26
      %29 call %27 ==> %30
      %30 label [i64] [i64]
      %31 = pop 0 : i64
      %32 = %24 + %31 : add.i64 i64
      %33 put 0 %32
      %34 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
