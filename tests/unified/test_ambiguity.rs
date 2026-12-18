use crate::prelude::*;

#[test]
fn test_ambiguity() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x, y) {
      let x = x + y + 1
      ; - x
    }
    ",
  );

  expect![[r#"
      ; foo : fun(int64, int64) -> (int64)
      %0 label [int64, int64] [int64]
      %1 = pop 0 : int64
      %2 = pop 1 : int64
      %3 = add.int64 %1 %2 : int64
      %4 = const.int64 1 : int64
      %5 = add.int64 %3 %4 : int64
      %6 = neg.int64 %5 : int64
      %7 put 0 %6
      %8 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
