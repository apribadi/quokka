use crate::prelude::*;

#[test]
fn test_projection() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      x.a.b[1].c-c-c(2, 3)
    }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL [Var(999)] [Atom(I64), Atom(I64)]
      %1 = POP 0 : '999
      %2 = CONST-I64 2 : i64
      %3 = CONST-I64 3 : i64
      %4 = CONST-I64 1 : i64
      %5 = %1 [ .a ] : '999
      %6 = %5 [ .b ] : Array['999]
      %7 = %6 [ %4 ] : '999
      %8 = %7 [ .c-c-c ] : fun (i64, i64) -> '999
      %9 PUT 0 %2
      %10 PUT 1 %3
      %11 TAIL-CALL %8
  "#]].assert_eq(out.drain(..).as_ref());
}
