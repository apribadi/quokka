use crate::prelude::*;

#[test]
fn test_ambiguity() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(p, x, y) {
      let x = y + x;
      - x
    }
    ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun('0, i64, i64) -> (i64)
      %0 LABEL ['0, i64, i64] [i64]
      %1 = POP 0 : '0
      %2 = POP 1 : i64
      %3 = POP 2 : i64
      %4 = OP2 %3 + %2 : add.i64 i64
      %5 = OP1 - %4 : neg.i64 i64
      %6 PUT 0 %5
      %7 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
