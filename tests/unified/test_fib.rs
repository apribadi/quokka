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
      ; fib : fun(int64) -> (int64)
      %0 label [int64] []
      %1 = pop 0 : int64
      %2 = const-int64 1 : int64
      %3 = def-local %2 : Local int64
      %4 = const-int64 0 : int64
      %5 = def-local %4 : Local int64
      %6 = def-local %1 : Local int64
      %7 jump ==> %8
      %8 label [] []
      %9 = [ %6 ] : int64
      %10 = const-int64 0 : int64
      %11 = %9 == %10 : cmpeq.int64 bool
      %12 cond %11 ==> %17 %13
      %13 label [] [int64]
      %14 = [ %5 ] : int64
      %15 put 0 %14
      %16 ret
      %17 label [] []
      %18 = [ %3 ] : int64
      %19 = [ %5 ] : int64
      %20 = %18 + %19 : add.int64 int64
      %21 = [ %5 ] : int64
      %22 [ %3 ] <- %21
      %23 [ %5 ] <- %20
      %24 = [ %6 ] : int64
      %25 = const-int64 1 : int64
      %26 = %24 - %25 : sub.int64 int64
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
      ; fib : fun(int64) -> (int64)
      %0 label [int64] []
      %1 = pop 0 : int64
      %2 = const-int64 1 : int64
      %3 = def-local %2 : Local int64
      %4 = const-int64 0 : int64
      %5 = def-local %4 : Local int64
      %6 = def-local %1 : Local int64
      %7 jump ==> %8
      %8 label [] []
      %9 = [ %6 ] : int64
      %10 = const-int64 0 : int64
      %11 = %9 == %10 : cmpeq.int64 bool
      %12 cond %11 ==> %13 %25
      %13 label [] []
      %14 = [ %3 ] : int64
      %15 = [ %5 ] : int64
      %16 = %14 + %15 : add.int64 int64
      %17 = [ %5 ] : int64
      %18 [ %3 ] <- %17
      %19 [ %5 ] <- %16
      %20 = [ %6 ] : int64
      %21 = const-int64 1 : int64
      %22 = %20 - %21 : sub.int64 int64
      %23 [ %6 ] <- %22
      %24 jump ==> %8
      %25 label [] [int64]
      %26 = [ %5 ] : int64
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
      ; aux : fun(int64, int64, int64) -> (int64)
      %0 label [int64, int64, int64] []
      %1 = pop 0 : int64
      %2 = pop 1 : int64
      %3 = pop 2 : int64
      %4 = const-int64 0 : int64
      %5 = %3 == %4 : cmpeq.int64 bool
      %6 cond %5 ==> %10 %7
      %7 label [] [int64]
      %8 put 0 %2
      %9 ret
      %10 label [] [int64, int64, int64]
      %11 = %1 + %2 : add.int64 int64
      %12 = const-int64 1 : int64
      %13 = %3 - %12 : sub.int64 int64
      %14 = instantiate «aux» : fun(int64, int64, int64) -> (int64)
      %15 put 0 %2
      %16 put 1 %11
      %17 put 2 %13
      %18 tail-call %14
      ; fib : fun(int64) -> (int64)
      %19 label [int64] [int64, int64, int64]
      %20 = pop 0 : int64
      %21 = const-int64 1 : int64
      %22 = const-int64 0 : int64
      %23 = instantiate «aux» : fun(int64, int64, int64) -> (int64)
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
      ; fib : fun(int64) -> (int64)
      %0 label [int64] []
      %1 = pop 0 : int64
      %2 = const-int64 0 : int64
      %3 = %1 == %2 : cmpeq.int64 bool
      %4 cond %3 ==> %9 %5
      %5 label [] [int64]
      %6 = const-int64 0 : int64
      %7 put 0 %6
      %8 ret
      %9 label [] []
      %10 = const-int64 1 : int64
      %11 = %1 == %10 : cmpeq.int64 bool
      %12 cond %11 ==> %17 %13
      %13 label [] [int64]
      %14 = const-int64 1 : int64
      %15 put 0 %14
      %16 ret
      %17 label [] [int64]
      %18 = const-int64 1 : int64
      %19 = %1 - %18 : sub.int64 int64
      %20 = instantiate «fib» : fun(int64) -> (int64)
      %21 put 0 %19
      %22 call %20 ==> %23
      %23 label [int64] [int64]
      %24 = pop 0 : int64
      %25 = const-int64 2 : int64
      %26 = %1 - %25 : sub.int64 int64
      %27 = instantiate «fib» : fun(int64) -> (int64)
      %28 put 0 %26
      %29 call %27 ==> %30
      %30 label [int64] [int64]
      %31 = pop 0 : int64
      %32 = %24 + %31 : add.int64 int64
      %33 put 0 %32
      %34 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
