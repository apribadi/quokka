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
      %0 label ['0, i64, i64] [i64]
      %1 = pop 0 : '0
      %2 = pop 1 : i64
      %3 = pop 2 : i64
      %4 = %3 + %2 : add.i64 i64
      %5 = - %4 : neg.i64 i64
      %6 put 0 %5
      %7 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
