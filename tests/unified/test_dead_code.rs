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
      ; foo : fun(bool) -> (int64)
      %0 label [bool] []
      %1 = pop 0 : bool
      %2 cond %1 ==> %7 %3
      %3 label [] [int64]
      %4 = const.int64 1 : int64
      %5 put 0 %4
      %6 ret
      %7 label [] [int64]
      %8 = const.int64 2 : int64
      %9 put 0 %8
      %10 ret
      ; one : fun() -> (int64)
      %11 label [] [int64]
      %12 = const.int64 1 : int64
      %13 put 0 %12
      %14 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
