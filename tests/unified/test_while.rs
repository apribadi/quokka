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
      === fun foo ===
      %0 LABEL 0 0 : [] []
      %1 JUMP ==> %2
      %2 LABEL 0 0 : [] []
      %3 JUMP ==> %2
  "#]].assert_eq(out.drain(..).as_ref());
}
