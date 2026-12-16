use crate::prelude::*;

#[test]
fn test_while() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo() { while (true) { continue } }
    ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun() -> '0
      %0 label [] []
      %1 jump ==> %2
      %2 label [] []
      %3 jump ==> %2
  "#]].assert_eq(out.drain(..).as_ref());
}
