use crate::prelude::*;

#[test]
fn test_projection() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      # x.a.b[1].c-c-c(2, 3)
      x[1](2, 3)
    }
    ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun(Array[fun(i64, i64) -> '0]) -> '0
      %0 label [Array[fun(i64, i64) -> '0]] [i64, i64]
      %1 = pop 0 : Array[fun(i64, i64) -> '0]
      %2 = const-i64 2 : i64
      %3 = const-i64 3 : i64
      %4 = const-i64 1 : i64
      %5 = %1 [ %4 ] : fun(i64, i64) -> '0
      %6 put 0 %2
      %7 put 1 %3
      %8 tail-call %5
  "#]].assert_eq(out.drain(..).as_ref());
}
