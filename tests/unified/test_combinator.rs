use crate::prelude::*;

#[test]
fn test_id() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun id(x) {
      x
    }
    ",
  );

  expect![[r#"
      ; id : ∀ '0 . fun('0) -> ('0)
      %0 label ['0] ['0]
      %1 = pop 0 : '0
      %2 put 0 %1
      %3 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_apply() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun app1(f, x) { f(x) }
    fun app2(f, x, y) { f(x, y) }
    fun id(x) { x }
    fun flip(x, y) { y, x }
    fun foo(x) { app1(id, x) }
    fun bar(x, y) { app2(flip, x, y) }
    fun baz(x) { app2(app1, id, x) }
    ",
  );

  expect![[r#"
      ; app1 : ∀ '0 '1 . fun(fun('0) -> '1, '0) -> '1
      %0 label [fun('0) -> '1, '0] ['0]
      %1 = pop 0 : fun('0) -> '1
      %2 = pop 1 : '0
      %3 put 0 %2
      %4 tail-call %1
      ; app2 : ∀ '0 '1 '2 . fun(fun('0, '1) -> '2, '0, '1) -> '2
      %5 label [fun('0, '1) -> '2, '0, '1] ['0, '1]
      %6 = pop 0 : fun('0, '1) -> '2
      %7 = pop 1 : '0
      %8 = pop 2 : '1
      %9 put 0 %7
      %10 put 1 %8
      %11 tail-call %6
      ; id : ∀ '0 . fun('0) -> ('0)
      %12 label ['0] ['0]
      %13 = pop 0 : '0
      %14 put 0 %13
      %15 ret
      ; flip : ∀ '0 '1 . fun('0, '1) -> ('1, '0)
      %16 label ['0, '1] ['1, '0]
      %17 = pop 0 : '0
      %18 = pop 1 : '1
      %19 put 0 %18
      %20 put 1 %17
      %21 ret
      ; foo : ∀ '0 . fun('0) -> ('0)
      %22 label ['0] [fun('0) -> ('0), '0]
      %23 = pop 0 : '0
      %24 = instantiate «id» : fun('0) -> ('0)
      %25 = instantiate «app1» : fun(fun('0) -> ('0), '0) -> ('0)
      %26 put 0 %24
      %27 put 1 %23
      %28 tail-call %25
      ; bar : ∀ '0 '1 . fun('0, '1) -> ('1, '0)
      %29 label ['0, '1] [fun('0, '1) -> ('1, '0), '0, '1]
      %30 = pop 0 : '0
      %31 = pop 1 : '1
      %32 = instantiate «flip» : fun('0, '1) -> ('1, '0)
      %33 = instantiate «app2» : fun(fun('0, '1) -> ('1, '0), '0, '1) -> ('1, '0)
      %34 put 0 %32
      %35 put 1 %30
      %36 put 2 %31
      %37 tail-call %33
      ; baz : ∀ '0 . fun('0) -> ('0)
      %38 label ['0] [fun(fun('0) -> ('0), '0) -> ('0), fun('0) -> ('0), '0]
      %39 = pop 0 : '0
      %40 = instantiate «app1» : fun(fun('0) -> ('0), '0) -> ('0)
      %41 = instantiate «id» : fun('0) -> ('0)
      %42 = instantiate «app2» : fun(fun(fun('0) -> ('0), '0) -> ('0), fun('0) -> ('0), '0) -> ('0)
      %43 put 0 %40
      %44 put 1 %41
      %45 put 2 %39
      %46 tail-call %42
  "#]].assert_eq(out.drain(..).as_ref());
}
