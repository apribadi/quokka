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
      === fun id ===
      %0 LABEL [Var(999)] [Var(999)]
      %1 = POP 0 : '999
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
      === fun app1 ===
      %0 LABEL [Fun([Var(999)], Var(999)), Var(999)] [Var(999)]
      %1 = POP 0 : fun ('999) -> '999
      %2 = POP 1 : '999
      %3 PUT 0 %2
      %4 TAIL-CALL %1
      === fun app2 ===
      %5 LABEL [Fun([Var(999), Var(999)], Var(999)), Var(999), Var(999)] [Var(999), Var(999)]
      %6 = POP 0 : fun ('999, '999) -> '999
      %7 = POP 1 : '999
      %8 = POP 2 : '999
      %9 PUT 0 %7
      %10 PUT 1 %8
      %11 TAIL-CALL %6
      === fun id ===
      %12 LABEL [Var(999)] [Var(999)]
      %13 = POP 0 : '999
      %14 PUT 0 %13
      %15 RET
      === fun flip ===
      %16 LABEL [Var(999), Var(999)] [Var(999), Var(999)]
      %17 = POP 0 : '999
      %18 = POP 1 : '999
      %19 PUT 0 %18
      %20 PUT 1 %17
      %21 RET
      === fun foo ===
      %22 LABEL [Var(999)] [Var(999), Var(999)]
      %23 = POP 0 : '999
      %24 = CONST id : '999
      %25 = CONST app1 : fun ('999, '999) -> '999
      %26 PUT 0 %24
      %27 PUT 1 %23
      %28 TAIL-CALL %25
      === fun bar ===
      %29 LABEL [Var(999), Var(999)] [Var(999), Var(999), Var(999)]
      %30 = POP 0 : '999
      %31 = POP 1 : '999
      %32 = CONST flip : '999
      %33 = CONST app2 : fun ('999, '999, '999) -> '999
      %34 PUT 0 %32
      %35 PUT 1 %30
      %36 PUT 2 %31
      %37 TAIL-CALL %33
      === fun baz ===
      %38 LABEL [Var(999)] [Var(999), Var(999), Var(999)]
      %39 = POP 0 : '999
      %40 = CONST app1 : '999
      %41 = CONST id : '999
      %42 = CONST app2 : fun ('999, '999, '999) -> '999
      %43 PUT 0 %40
      %44 PUT 1 %41
      %45 PUT 2 %39
      %46 TAIL-CALL %42
  "#]].assert_eq(out.drain(..).as_ref());
}
