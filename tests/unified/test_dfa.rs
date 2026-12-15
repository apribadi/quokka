use crate::prelude::*;
use quokka::dfa::scan;

fn dump(o: &mut String, source: &[u8]) {
  scan(source, |token, is_attached, span| {
    write!(o, "«{}» {:?} {}\n", str::from_utf8(span).unwrap(), token, is_attached);
  });
}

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

  dump(&mut o, source);

  expect_test::expect![[r#"
      «app1» Error false
      «(» Error true
      «f» Error true
      «)» Error true
      «*» Mul false
      «/» Div false
      «+++++» Error false
      «foo» Error false
      «100» Error false
      «+100» Error false
      «-=» Error false
      «...» Error false
      «:::» Error true
      «...» Error true
      «:::» Error true
      «only-kebob-case» Error false
      «_» Underscore false
      «`» Error true
      «`» Backtick true
      «'» Apostrophe true
      «asdf@@@» Error false
      «@@123» Error false
      «000» Error false
      «0.0.0.0» Error false
      «+0.0.0.0» Error false
      «1.1.1.1» Error false
      «-1.1.1.1» Error false
      «a» Error false
      «,» Error true
      «b» Error true
      «,» Error true
      «c» Error true
      «foo» Error false
      «.» Error true
      «bar» Error true
      «.» Error true
      «baz» Error true
      «foo» Error false
      «:» Error true
      «bar» Error true
      «:» Error true
      «baz» Error true
      «\» Backslash false
      «\» Backslash true
      «\» Backslash true
      «\» Backslash false
      «foo» Error true
      «\» Backslash false
      «(» LParen true
      «x» Error true
      «)» Error true
      «0foo.bar» Error false
      «0foo» Error false
      «:» Error true
      «bar» Error true
      «a0» Error false
      «.» Error true
      «b» Error true
      «++0» Error false
      «.» Error true
      «a» Error true
      «"foo\\"» Error false
      «"foo\""» Error false
      «.» Dot true
      «len» Error true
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

  dump(&mut o, source);

  expect_test::expect![[r#"
      «fun» Error false
      «fib» Error false
      «(» Error true
      «n» Error true
      «)» Error true
      «{» LBrace false
      «if» Error false
      «(» LParen false
      «n» Error true
      «<=» Error false
      «2» Error false
      «)» Error true
      «{» LBrace false
      «return» Error false
      «n» Error false
      «}» RBrace false
      «else» Error false
      «{» LBrace false
      «return» Error false
      «fib» Error false
      «(» Error true
      «n» Error true
      «-» Sub false
      «1» Error false
      «)» Error true
      «+» Add false
      «fib» Error false
      «(» Error true
      «n» Error true
      «-» Sub false
      «2» Error false
      «)» Error true
      «}» RBrace false
      «}» RBrace false
  "#]].assert_eq(o.drain(..).as_str());
}
