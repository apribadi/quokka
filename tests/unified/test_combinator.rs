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
      %0 LABEL ['0] ['0]
      %1 = POP 0 : '0
      %2 PUT 0 %1
      %3 RET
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
      %0 LABEL [fun('0) -> '1, '0] ['0]
      %1 = POP 0 : fun('0) -> '1
      %2 = POP 1 : '0
      %3 PUT 0 %2
      %4 TAIL-CALL %1
      ; app2 : ∀ '0 '1 '2 . fun(fun('0, '1) -> '2, '0, '1) -> '2
      %5 LABEL [fun('0, '1) -> '2, '0, '1] ['0, '1]
      %6 = POP 0 : fun('0, '1) -> '2
      %7 = POP 1 : '0
      %8 = POP 2 : '1
      %9 PUT 0 %7
      %10 PUT 1 %8
      %11 TAIL-CALL %6
      ; id : ∀ '0 . fun('0) -> ('0)
      %12 LABEL ['0] ['0]
      %13 = POP 0 : '0
      %14 PUT 0 %13
      %15 RET
      ; flip : ∀ '0 '1 . fun('0, '1) -> ('1, '0)
      %16 LABEL ['0, '1] ['1, '0]
      %17 = POP 0 : '0
      %18 = POP 1 : '1
      %19 PUT 0 %18
      %20 PUT 1 %17
      %21 RET
      ; foo : ∀ '0 . fun('0) -> ('0)
      %22 LABEL ['0] [fun('0) -> ('0), '0]
      %23 = POP 0 : '0
      %24 = INSTANTIATE id : fun('0) -> ('0)
      %25 = INSTANTIATE app1 : fun(fun('0) -> ('0), '0) -> ('0)
      %26 PUT 0 %24
      %27 PUT 1 %23
      %28 TAIL-CALL %25
      ; bar : ∀ '0 '1 . fun('0, '1) -> ('1, '0)
      %29 LABEL ['0, '1] [fun('0, '1) -> ('1, '0), '0, '1]
      %30 = POP 0 : '0
      %31 = POP 1 : '1
      %32 = INSTANTIATE flip : fun('0, '1) -> ('1, '0)
      %33 = INSTANTIATE app2 : fun(fun('0, '1) -> ('1, '0), '0, '1) -> ('1, '0)
      %34 PUT 0 %32
      %35 PUT 1 %30
      %36 PUT 2 %31
      %37 TAIL-CALL %33
      ; baz : ∀ '0 . fun('0) -> ('0)
      %38 LABEL ['0] [fun(fun('0) -> ('0), '0) -> ('0), fun('0) -> ('0), '0]
      %39 = POP 0 : '0
      %40 = INSTANTIATE app1 : fun(fun('0) -> ('0), '0) -> ('0)
      %41 = INSTANTIATE id : fun('0) -> ('0)
      %42 = INSTANTIATE app2 : fun(fun(fun('0) -> ('0), '0) -> ('0), fun('0) -> ('0), '0) -> ('0)
      %43 PUT 0 %40
      %44 PUT 1 %41
      %45 PUT 2 %39
      %46 TAIL-CALL %42
  "#]].assert_eq(out.drain(..).as_ref());
}
