use crate::prelude::*;
use quokka::scan::Lexer;
use quokka::token::Token;

fn scan(o: &mut String, source: &[u8]) {
  let mut t = Lexer::new(source);
  let mut k = 0;
  loop {
    let tok = t.next();
    write!(
        o,
        "«{}» {:?} {}\n",
        str::from_utf8(t.span()).unwrap(),
        tok,
        t.is_attached()
      );
    if tok == Token::Eof { k += 1; if k == 3 { break; } }
  }
}

#[test]
fn test_scan() {
  let mut o = String::new();

  let source =
    br#"
      ;;;
      app1(f)
      * /
      +++++ foo 100 +100 -=
      ...::...::
      only-kebob-case
      _``'
      asdf@@@
      @@123 # blah blah
      000
      0.0.0.0
      +0.0.0.0
      1.1.1.1
      -1.1.1.1
      >> <<
      a,b,c
      foo.bar.baz
      foo:bar:baz
      foo/bar/baz
      \\\
      \foo
      \(x) # foo\
      0foo.bar
      0foo:bar
      a0.b
      ++0.a
      "foo\\"
      "foo\"".len"#;

  scan(&mut o, source);

  expect_test::expect![[r#"
      «;» Semi false
      «;» Semi true
      «;» Semi true
      «app1» Symbol false
      «(» LParen true
      «f» Symbol true
      «)» RParen true
      «*» Mul false
      «/» Div false
      «+++++» Error false
      «foo» Symbol false
      «100» Num false
      «+100» Num false
      «-=» SubEqual false
      «...» DotDotDot false
      «::» ColCol true
      «...» DotDotDot true
      «::» ColCol true
      «only-kebob-case» Symbol false
      «_» Underscore false
      «`» Backtick true
      «`» Backtick true
      «'» Apostrophe true
      «asdf@@@» Error false
      «@@123» Error false
      «000» Num false
      «0.0.0.0» Num false
      «+0.0.0.0» Num false
      «1.1.1.1» Num false
      «-1.1.1.1» Num false
      «>>» Shr false
      «<<» Shl false
      «a» Symbol false
      «,» Comma true
      «b» Symbol true
      «,» Comma true
      «c» Symbol true
      «foo» Symbol false
      «.» Dot true
      «bar» Symbol true
      «.» Dot true
      «baz» Symbol true
      «foo» Symbol false
      «:» Colon true
      «bar» Symbol true
      «:» Colon true
      «baz» Symbol true
      «foo» Symbol false
      «/» Div true
      «bar» Symbol true
      «/» Div true
      «baz» Symbol true
      «\» Backslash false
      «\» Backslash true
      «\» Backslash true
      «\» Backslash false
      «foo» Symbol true
      «\» Backslash false
      «(» LParen true
      «x» Symbol true
      «)» RParen true
      «0foo.bar» Num false
      «0foo» Num false
      «:» Colon true
      «bar» Symbol true
      «a0» Symbol false
      «.» Dot true
      «b» Symbol true
      «++0» Error false
      «.» Dot true
      «a» Symbol true
      «"foo\\"» Quote false
      «"foo\""» Quote false
      «.» Dot true
      «len» Symbol true
      «» Eof true
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  let source =
    br#"
    fun fib(n) {
      if (n <= 2) {
        return n # blah
      } else {
        return fib(n - 1) + fib(n - 2)
      }
    }
    "#;

  scan(&mut o, source);

  expect_test::expect![[r#"
      «fun» Fun false
      «fib» Symbol false
      «(» LParen true
      «n» Symbol true
      «)» RParen true
      «{» LBrace false
      «if» If false
      «(» LParen false
      «n» Symbol true
      «<=» CmpLe false
      «2» Num false
      «)» RParen true
      «{» LBrace false
      «return» Return false
      «n» Symbol false
      «}» RBrace false
      «else» Else false
      «{» LBrace false
      «return» Return false
      «fib» Symbol false
      «(» LParen true
      «n» Symbol true
      «-» Sub false
      «1» Num false
      «)» RParen true
      «+» Add false
      «fib» Symbol false
      «(» LParen true
      «n» Symbol true
      «-» Sub false
      «2» Num false
      «)» RParen true
      «}» RBrace false
      «}» RBrace false
      «» Eof false
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());
}

#[test]
fn test_eof() {
  let mut o = String::new();

  scan(&mut o, br#""#);

  expect_test::expect![[r#"
      «» Eof false
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  scan(&mut o, br#"#"#);

  expect_test::expect![[r#"
      «» Eof false
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  scan(&mut o, br#"1"#);

  expect_test::expect![[r#"
      «1» Num false
      «» Eof true
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  scan(&mut o, br#"foo bar"#);

  expect_test::expect![[r#"
      «foo» Symbol false
      «bar» Symbol false
      «» Eof true
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  scan(&mut o, br#"foo bar "baz"#);

  expect_test::expect![[r#"
      «foo» Symbol false
      «bar» Symbol false
      «"baz» Error false
      «» Eof true
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());

  scan(&mut o, br#"foo bar"baz\"#);

  expect_test::expect![[r#"
      «foo» Symbol false
      «bar» Symbol false
      «"baz\» Error true
      «» Eof true
      «» Eof true
      «» Eof true
  "#]].assert_eq(o.drain(..).as_str());
}
