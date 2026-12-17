use crate::prelude::*;

#[test]
fn test_ambiguity() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(p, x) {
      let x = x + 1
      - x
    }
    ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun('0, i64) -> ()
      %0 label ['0, i64] []
      %1 = pop 0 : '0
      %2 = pop 1 : i64
      %3 = const-i64 1 : i64
      %4 = %2 + %3 : add.i64 i64
      %5 = %4 - %2 : sub.i64 i64
      %6 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
