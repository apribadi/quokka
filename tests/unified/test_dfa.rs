use crate::prelude::*;
use quokka::dfa::scan;

#[test]
fn test_scan() {
  let mut o = String::new();

  let source =
    br#"
      app1(f)
      * /
      +++++ foo 100 +100 -=
      ...:::...:::
      only-kebob-case
      _``'
      asdf@@@
      @@123 ; blah blah
      000
      0.0.0.0
      +0.0.0.0
      1.1.1.1
      -1.1.1.1
      a,b,c
      foo.bar.baz
      foo:bar:baz
      \\\
      \foo
      \(x) ; foo\
      0foo.bar
      0foo:bar
      a0.b
      ++0.a
      "foo\\"
      "foo\"".len
      ;"#;

  scan(source, |s| { write!(&mut o, "{}\n", str::from_utf8(s).unwrap()); });

  expect_test::expect![[r#"
      app1
      (
      f
      )
      *
      /
      +++++
      foo
      100
      +100
      -=
      ...
      :::
      ...
      :::
      only-kebob-case
      _
      `
      `
      '
      asdf@@@
      @@123
      000
      0.0.0.0
      +0.0.0.0
      1.1.1.1
      -1.1.1.1
      a
      ,
      b
      ,
      c
      foo
      .
      bar
      .
      baz
      foo
      :
      bar
      :
      baz
      \
      \
      \
      \
      foo
      \
      (
      x
      )
      0foo.bar
      0foo
      :
      bar
      a0
      .
      b
      ++0
      .
      a
      "foo\\"
      "foo\""
      .
      len
  "#]].assert_eq(o.drain(..).as_str());

  let source =
    br#"
    fun fib(n) {
      if (n <= 2) {
        return n ; blah
      } else {
        return fib(n - 1) + fib(n - 2)
      }
    }
    "#;

  scan(source, |s| { write!(&mut o, "{}\n", str::from_utf8(s).unwrap()); });

  expect_test::expect![[r#"
      fun
      fib
      (
      n
      )
      {
      if
      (
      n
      <=
      2
      )
      {
      return
      n
      }
      else
      {
      return
      fib
      (
      n
      -
      1
      )
      +
      fib
      (
      n
      -
      2
      )
      }
      }
  "#]].assert_eq(o.drain(..).as_str());
}
