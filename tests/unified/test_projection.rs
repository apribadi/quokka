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
      ; foo : ∀ '0 . fun(Array[fun(int64, int64) -> '0]) -> '0
      %0 label [Array[fun(int64, int64) -> '0]] [int64, int64]
      %1 = pop 0 : Array[fun(int64, int64) -> '0]
      %2 = const-int64 2 : int64
      %3 = const-int64 3 : int64
      %4 = const-int64 1 : int64
      %5 = %1 [ %4 ] : fun(int64, int64) -> '0
      %6 put 0 %2
      %7 put 1 %3
      %8 tail-call %5
  "#]].assert_eq(out.drain(..).as_ref());
}
