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
      %0 LABEL [] [i64]
      %1 = CONST-I64 1 : i64
      %2 PUT 0 %1
      %3 RET
      ; bar : ∀ '0 . fun() -> '0
      %4 LABEL [] []
      %5 JUMP ==> %6
      %6 LABEL [] []
      %7 JUMP ==> %6
      ; baz : fun() -> (i64)
      %8 LABEL [] [i64]
      %9 = CONST-I64 1 : i64
      %10 PUT 0 %9
      %11 RET
      ; qux : fun() -> (i64)
      %12 LABEL [] [i64]
      %13 = CONST-I64 1 : i64
      %14 = CONST-I64 2 : i64
      %15 = OP2 %13 + %14 : add.i64 i64
      %16 PUT 0 %15
      %17 RET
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
      %0 LABEL ['0] ['0]
      %1 = POP 0 : '0
      %2 PUT 0 %1
      %3 RET
  "#]].assert_eq(out.drain(..).as_ref());
}
