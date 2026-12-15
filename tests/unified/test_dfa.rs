use crate::prelude::*;
use quokka::dfa::scan;

fn dump(o: &mut String, source: &[u8]) {
  scan(source, |is_attached, s| {
    write!(o, "«{}» {}\n", str::from_utf8(s).unwrap(), is_attached);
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
      «app1» false
      «(» true
      «f» true
      «)» true
      «*» false
      «/» false
      «+++++» false
      «foo» false
      «100» false
      «+100» false
      «-=» false
      «...» false
      «:::» true
      «...» true
      «:::» true
      «only-kebob-case» false
      «_» false
      «`» true
      «`» true
      «'» true
      «asdf@@@» false
      «@@123» false
      «000» false
      «0.0.0.0» false
      «+0.0.0.0» false
      «1.1.1.1» false
      «-1.1.1.1» false
      «a» false
      «,» true
      «b» true
      «,» true
      «c» true
      «foo» false
      «.» true
      «bar» true
      «.» true
      «baz» true
      «foo» false
      «:» true
      «bar» true
      «:» true
      «baz» true
      «\» false
      «\» true
      «\» true
      «\» false
      «foo» true
      «\» false
      «(» true
      «x» true
      «)» true
      «0foo.bar» false
      «0foo» false
      «:» true
      «bar» true
      «a0» false
      «.» true
      «b» true
      «++0» false
      «.» true
      «a» true
      «"foo\\"» false
      «"foo\""» false
      «.» true
      «len» true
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
      «fun» false
      «fib» false
      «(» true
      «n» true
      «)» true
      «{» false
      «if» false
      «(» false
      «n» true
      «<=» false
      «2» false
      «)» true
      «{» false
      «return» false
      «n» false
      «}» false
      «else» false
      «{» false
      «return» false
      «fib» false
      «(» true
      «n» true
      «-» false
      «1» false
      «)» true
      «+» false
      «fib» false
      «(» true
      «n» true
      «-» false
      «2» false
      «)» true
      «}» false
      «}» false
  "#]].assert_eq(o.drain(..).as_str());
}
