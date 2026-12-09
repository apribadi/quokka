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
      %1 = POP 0 : Var(999)
      %2 = CONST-I64 2 : Atom(I64)
      %3 = CONST-I64 3 : Atom(I64)
      %4 = CONST-I64 1 : Atom(I64)
      %5 = %1 [ .a ] : Var(999)
      %6 = %5 [ .b ] : Array(Var(999))
      %7 = %6 [ %4 ] : Var(999)
      %8 = %7 [ .c-c-c ] : Var(999)
      %9 PUT 0 %2
      %10 PUT 1 %3
      %11 TAIL-CALL %8
  "#]].assert_eq(out.drain(..).as_ref());
}
