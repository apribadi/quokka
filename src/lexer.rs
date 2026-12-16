use crate::token::Token;
use std::mem::transmute;

pub struct Lexer<'a> {
  source: &'a [u8],
  index: usize,
  flags: u64,
  state: u64,
  count: usize,
  is_attached: bool,
  span: &'a [u8],
  transition: &'static [(u64, u64); 256],
  classify: &'static [unsafe fn(&[u8]) -> Token; 8],
}

impl<'a> Lexer<'a> {
  pub fn new(source: &'a [u8]) -> Self {
    Self {
      source,
      index: 0,
      flags: 2,
      state: 0,
      count: 0,
      is_attached: false,
      span: &[],
      transition: &TRANSITION,
      classify: &CLASSIFY,
    }
  }

  pub fn is_attached(&self) -> bool {
    self.is_attached
  }

  pub fn span(&self) -> &'a [u8] {
    self.span
  }

  pub fn next(&mut self) -> Token {
    let source = self.source;
    let transition = self.transition;
    let classify = self.classify;
    let mut i = self.index;
    let mut v = self.flags;
    let mut s = self.state;
    let mut n = self.count;
    loop {
      let c =
        if i < source.len() {
          source[i]
        } else if i == source.len() {
          0x0a // newline
        } else {
          debug_assert!(i == source.len() + 1);
          let a = i - 1 - (n - self.count);
          let b = i - 1;
          let t = if n > self.count { Token::Error } else { Token::Eof };
          let is_attached = a + 1 == self.index;
          let span = unsafe { source.get_unchecked(a .. b) };
          self.index = i;
          self.flags = v;
          self.state = s;
          self.count = n;
          self.is_attached = is_attached;
          self.span = span;
          return t;
        };
      let e = transition[c as usize];
      let u = v;
      i = i + 1;
      v = e.1.wrapping_shr(s as u32);
      s = e.0.wrapping_shr(s as u32);
      n = n + (u & 1) as usize;
      if ((u & 1) != 0) & (v & 2 != 0) {
        let a = i - 1 - (n - self.count);
        let b = i - 1;
        let is_attached = a + 1 == self.index;
        let span = unsafe { source.get_unchecked(a .. b) };
        self.index = i;
        self.flags = v;
        self.state = s;
        self.count = n;
        self.is_attached = is_attached;
        self.span = span;
        let f = classify[((u >> 2) & 0x07) as usize];
        return unsafe { f(span) };
      }
    }
  }
}

static CLASSIFY: [unsafe fn(&[u8]) -> Token; 8] = [
  classify_0,
  classify_1,
  classify_2,
  classify_3,
  classify_4,
  classify_5,
  classify_6,
  classify_7,
];

fn classify_0(_: &[u8]) -> Token {
  Token::Error
}

unsafe fn classify_1(span: &[u8]) -> Token {
  unsafe { transmute::<u8, Token>(*span.get_unchecked(0)) }
}

fn classify_2(span: &[u8]) -> Token {
  match span.len() {
  | 3 => Token::DotDotDot,
  | _ => Token::Error,
  }
}

fn classify_3(span: &[u8]) -> Token {
  match span.len() {
  | 2 => Token::ColCol,
  | _ => Token::Error,
  }
}

fn classify_4(span: &[u8]) -> Token {
  match span {
  | b"break" => Token::Break,
  | b"continue" => Token::Continue,
  | b"do" => Token::Do,
  | b"elif" => Token::Elif,
  | b"else" => Token::Else,
  | b"false" => Token::False,
  | b"for" => Token::For,
  | b"fun" => Token::Fun,
  | b"if" => Token::If,
  | b"let" => Token::Let,
  | b"loop" => Token::Loop,
  | b"mut" => Token::Mut,
  | b"return" => Token::Return,
  | b"true" => Token::True,
  | b"while" => Token::While,
  | _ => Token::Symbol,
  }
}

fn classify_5(_: &[u8]) -> Token {
  // TODO: rescan for more fine grained classification
  Token::Num
}

fn classify_6(span: &[u8]) -> Token {
  match span {
  | b"==" => Token::CmpEq,
  | b">=" => Token::CmpGe,
  | b"<=" => Token::CmpLe,
  | b"!=" => Token::CmpNe,
  | b"<<" => Token::Shl,
  | b">>" => Token::Shr,
  | b"+=" => Token::AddEqual,
  | b"-=" => Token::SubEqual,
  | b"&&" => Token::ShortCircuitAnd,
  | b"||" => Token::ShortCircuitOr,
  | _ => Token::Error,
  }
}

fn classify_7(_: &[u8]) -> Token {
  Token::Quote
}

const NUM_STATES: usize = 11;
const NUM_GROUPS: usize = 14;

const A: u8 = 10;
const B: u8 = 11;
const C: u8 = 12;
const D: u8 = 13;
// const E: u8 = 14;
// const F: u8 = 15;

// GROUP
//
// 0 - illegal
// 1 - space        HT SP
// 2 - newline      LF
// 3 - hash         #
// 4 - punctuation  ' ( ) , / ; [ ] ` { }
// 5 - dot          .
// 6 - colon        :
// 7 - plus         +
// 8 - hyphen       -
// 9 - digit        0 1 2 3 4 5 6 7 8 9
// A - letter       A Z a z
// B - operator     ! $ % & * < = > ? @ ^ _ | ~
// C - quote        "
// D - backslash    \

// STATE
//
// 0 - init
// 1 - quote
// 2 - illegal
// 3 - comment
// 4 - symbol
// 5 - dots
// 6 - colons
// 7 - sign
// 8 - number
// 9 - operator
// A - quote escape

// FLAG
// 1 - continue
// 2 - skip
// 3 - start

// KIND
// 0 - illegal
// 1 - punctuation / 1-character operator
// 2 - dots
// 3 - colon
// 4 - symbol
// 5 - number
// 6 - operator
// 7 - quote

static GROUP: [u8; 256] = [
  0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  1, B, C, 3, B, B, B, 4, 4, 4, B, 7, 4, 8, 5, 4,
  9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 6, 4, B, B, B, B,
  B, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A,
  A, A, A, A, A, A, A, A, A, A, A, 4, D, 4, B, B,
  4, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A,
  A, A, A, A, A, A, A, A, A, A, A, 4, B, 4, B, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];


static STEP: [[u8; NUM_STATES]; NUM_GROUPS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [2, 1, 2, 3, 2, 2, 2, 2, 2, 2, 1], // illegal
  [0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 1], // space
  [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1], // newline
  [3, 1, 3, 3, 3, 3, 3, 3, 3, 3, 1], // hash
  [0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 1], // punctuation
  [5, 1, 5, 3, 5, 5, 5, 5, 8, 5, 1], // dot
  [6, 1, 6, 3, 6, 6, 6, 6, 6, 6, 1], // colon
  [7, 1, 7, 3, 9, 7, 7, 9, 8, 9, 1], // plus
  [7, 1, 7, 3, 4, 7, 7, 9, 8, 9, 1], // hyphen
  [8, 1, 8, 3, 4, 8, 8, 8, 8, 9, 1], // digit
  [4, 1, 4, 3, 4, 4, 4, 9, 8, 9, 1], // letter
  [9, 1, 9, 3, 9, 9, 9, 9, 8, 9, 1], // operator
  [1, 0, 1, 3, 1, 1, 1, 1, 1, 1, 1], // quote
  [0, A, 0, 3, 0, 0, 0, 0, 0, 0, 1], // backslash
];

static FLAG: [[u8; NUM_STATES]; NUM_GROUPS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [3, 1, 1, 2, 3, 3, 3, 3, 3, 3, 1], // illegal
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // space
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // newline
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // hash
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // punctuation
  [3, 1, 3, 2, 3, 1, 3, 3, 1, 3, 1], // dot
  [3, 1, 3, 2, 3, 3, 1, 3, 3, 3, 1], // colon
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // plus
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // hyphen
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // digit
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // letter
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // operator
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // quote
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // backslash
];

static KIND: [[u8; NUM_STATES]; NUM_GROUPS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // illegal
  [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // space
  [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // newline
  [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // hash
  [1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0], // punctuation
  [1, 0, 1, 0, 1, 2, 1, 1, 5, 1, 0], // dot
  [1, 0, 1, 0, 1, 1, 3, 1, 1, 1, 0], // colon
  [1, 0, 1, 0, 6, 1, 1, 6, 5, 6, 0], // plus
  [1, 0, 1, 0, 4, 1, 1, 6, 5, 6, 0], // hyphen
  [5, 0, 5, 0, 4, 5, 5, 5, 5, 6, 0], // digit
  [4, 0, 4, 0, 4, 4, 4, 6, 5, 6, 0], // letter
  [1, 0, 1, 0, 6, 1, 1, 6, 5, 6, 0], // operator
  [0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0], // quote
  [1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0], // backslash
];

const fn init(table: &mut [(u64, u64); 256]) {
  let mut c = 0usize;
  while c <= 255 {
    let mut a = 0u64;
    let mut b = 0u64;
    let mut k = 0usize;
    while k < NUM_STATES {
      let x = STEP[GROUP[c] as usize][k] * 6;
      let y = FLAG[GROUP[c] as usize][k] | KIND[GROUP[c] as usize][k] << 2;
      a |= (x as u64) << k * 6;
      b |= (y as u64) << k * 6;
      k += 1;
    }
    table[c] = (a, b);
    c += 1;
  }
}

static TRANSITION: [(u64, u64); 256] = {
  let mut table = [(0, 0); 256];
  init(&mut table);
  table
};
