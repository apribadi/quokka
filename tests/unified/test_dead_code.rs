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
      ; foo : fun(bool) -> (i64)
      %0 label [bool] []
      %1 = pop 0 : bool
      %2 cond %1 ==> %7 %3
      %3 label [] [i64]
      %4 = const-i64 1 : i64
      %5 put 0 %4
      %6 ret
      %7 label [] [i64]
      %8 = const-i64 2 : i64
      %9 put 0 %8
      %10 ret
      ; one : fun() -> (i64)
      %11 label [] [i64]
      %12 = const-i64 1 : i64
      %13 put 0 %12
      %14 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
