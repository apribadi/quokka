use crate::prelude::*;

#[test]
fn test_dead_code() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(p) {
      if (p) { return 1 } else { return 2 }
      3
    }

    fun one() { 1 }
  ",
  );

  expect![[r#"
      === fun foo ===
      %0 LABEL [Atom(Bool)] []
      %1 = POP 0 : Atom(Bool)
      %2 COND %1 ==> %7 %3
      %3 LABEL [] [Atom(I64)]
      %4 = CONST-I64 1 : Atom(I64)
      %5 PUT 0 %4
      %6 RET
      %7 LABEL [] [Atom(I64)]
      %8 = CONST-I64 2 : Atom(I64)
      %9 PUT 0 %8
      %10 RET
      === fun one ===
      %11 LABEL [] [Atom(I64)]
      %12 = CONST-I64 1 : Atom(I64)
      %13 PUT 0 %12
      %14 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
