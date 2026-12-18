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
      ; foo : ∀ '0 . fun('0, int64) -> ()
      %0 label ['0, int64] []
      %1 = pop 0 : '0
      %2 = pop 1 : int64
      %3 = const-int64 1 : int64
      %4 = add.int64 %2 %3 : int64
      %5 = sub.int64 %4 %2 : int64
      %6 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
