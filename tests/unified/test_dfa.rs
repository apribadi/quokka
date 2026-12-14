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
      "foo\"".len
      ;"#;

  // let source = "foo bar 123 αβ 456 ".as_bytes();

  quokka::dfa::scan(source, &mut |s| {
    write!(&mut o, "{:?}\n", str::from_utf8(s).unwrap());
    // write!(&mut o, "{:?}\n", s);
  });

  expect_test::expect![[r#"
      "app1"
      "("
      "f"
      ")"
      "*"
      "/"
      "+++++"
      "foo"
      "100"
      "+100"
      "-="
      "only-kebob-case"
      "_"
      "`"
      "`"
      "'"
      "asdf@@@"
      "@@123"
      "000"
      "0.0.0.0"
      "+0.0.0.0"
      "1.1.1.1"
      "-1.1.1.1"
      "a"
      ","
      "b"
      ","
      "c"
      "foo"
      "."
      "bar"
      "."
      "baz"
      "\"foo\\\"\""
      "."
      "len"
  "#]].assert_eq(o.drain(..).as_str());
}
