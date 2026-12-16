use crate::prelude::*;

#[test]
fn test_loop() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo() { loop { break 1 } }
    fun bar() { loop { continue } }
    fun baz() { loop { return 1 } }
    fun qux() { let x, y = loop { break 1, 2 } return x + y }
  ",
  );

  expect![[r#"
      ; foo : fun() -> (i64)
      %0 label [] [i64]
      %1 = const-i64 1 : i64
      %2 put 0 %1
      %3 ret
      ; bar : ∀ '0 . fun() -> '0
      %4 label [] []
      %5 jump ==> %6
      %6 label [] []
      %7 jump ==> %6
      ; baz : fun() -> (i64)
      %8 label [] [i64]
      %9 = const-i64 1 : i64
      %10 put 0 %9
      %11 ret
      ; qux : fun() -> (i64)
      %12 label [] [i64]
      %13 = const-i64 1 : i64
      %14 = const-i64 2 : i64
      %15 = %13 + %14 : add.i64 i64
      %16 put 0 %15
      %17 ret
  "#]].assert_eq(out.drain(..).as_ref());
}

#[test]
fn test_loop_nest() {
  let mut out = String::new();

  test(
    &mut out,
    "
    fun foo(x) {
      let y =
        loop {
          let y =
            loop {
              let y = loop { break x }
              break y
            }
          break y
        }
      return y
    }
  ",
  );

  expect![[r#"
      ; foo : ∀ '0 . fun('0) -> ('0)
      %0 label ['0] ['0]
      %1 = pop 0 : '0
      %2 put 0 %1
      %3 ret
  "#]].assert_eq(out.drain(..).as_ref());
}
