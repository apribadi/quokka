pub fn scan(source: &[u8], f: impl FnMut(bool, &[u8])) {
  let mut f = f;
  let mut t = Lexer::new(source);
  while let Some(s) = t.next() {
    f(s.0, s.1)
  }
}

pub struct Lexer<'a> {
  table: &'static [(u64, u64); 256],
  source: &'a [u8],
  index: usize,
  flags: u64,
  state: u64,
  count: usize,
}

impl<'a> Lexer<'a> {
  pub fn new(source: &'a [u8]) -> Self {
    Self {
      table: &TABLE,
      source,
      index: 0,
      flags: 2,
      state: 0,
      count: 0,
    }
  }

  #[inline(never)]
  pub fn next(&mut self) -> Option<(bool, &'a [u8])> {
    let table = self.table;
    let source = self.source;
    let mut i = self.index;
    let mut u = self.flags;
    let mut s = self.state;
    let mut n = self.count;
    let token =
      loop {
        let c =
          if i < source.len() {
            source[i]
          } else if i == source.len() {
            0
          } else {
            break None;
          };
        let t = table[c as usize];
        let p = u & 1;
        i = i + 1;
        u = t.1.wrapping_shr(s as u32);
        s = t.0.wrapping_shr(s as u32);
        n = n + p as usize;
        if (p != 0) & (u & 2 != 0) {
          let k = n - self.count;
          let a = i - 1 - k;
          let b = i - 1;
          let y = a + 1 == self.index;
          let z = unsafe { source.get_unchecked(a .. b) };
          break Some((y, z));
        }
      };
    self.index = i;
    self.flags = u;
    self.state = s;
    self.count = n;
    token
  }
}

const NUM_STATES: usize = 11;
const NUM_GROUPS: usize = 14;

const A: u8 = 10;
const B: u8 = 11;
const C: u8 = 12;
const D: u8 = 13;
/*
const E: u8 = 14;
const F: u8 = 15;
*/

// BYTE GROUP
//
// 0 - illegal
// 1 - space        HT SP
// 2 - newline      LF
// 3 - semicolon    ;
// 4 - punctuation  ' ( ) , [ ] ` { }
// 5 - dot          .
// 6 - colon        :
// 7 - plus         +
// 8 - hyphen       -
// 9 - digit        0 1 2 3 4 5 6 7 8 9
// A - letter       A Z a z
// B - symbol       ! # $ % & * / < = > ? @ ^ _ | ~
// C - quote        "
// D - backslash    \

// STATE
//
// 0 - init
// 1 - quote
// 2 - illegal
// 3 - comment
// 4 - identifier
// 5 - dots
// 6 - colons
// 7 - sign
// 8 - number
// 9 - symbol
// A - quote escape

// FLAG
// 1 - continue
// 2 - skip
// 3 - start

// KIND
// 0 - illegal
// 1 - punctuation / 1 character operator
// 2 - dots
// 3 - colon
// 4 - number
// 5 - symbol
// 6 - quote

static GROUP: [u8; 256] = [
  0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  1, B, C, B, B, B, B, 4, 4, 4, B, 7, 4, 8, 5, B,
  9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 6, 3, B, B, B, B,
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
  [3, 1, 3, 3, 3, 3, 3, 3, 3, 3, 1], // semicolon
  [0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 1], // punctuation
  [5, 1, 5, 3, 5, 5, 5, 5, 8, 5, 1], // dot
  [6, 1, 6, 3, 6, 6, 6, 6, 6, 6, 1], // colon
  [7, 1, 7, 3, 9, 7, 7, 9, 8, 9, 1], // plus
  [7, 1, 7, 3, 4, 7, 7, 9, 8, 9, 1], // hyphen
  [8, 1, 8, 3, 4, 8, 8, 8, 8, 9, 1], // digit
  [4, 1, 9, 3, 4, 9, 9, 9, 8, 9, 1], // letter
  [9, 1, 9, 3, 9, 9, 9, 9, 8, 9, 1], // symbol
  [1, 0, 1, 3, 1, 1, 1, 1, 1, 1, 1], // quote
  [0, A, 0, 3, 0, 0, 0, 0, 0, 0, 1], // backslash
];

static FLAG: [[u8; NUM_STATES]; NUM_GROUPS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [3, 1, 1, 2, 3, 3, 3, 3, 3, 3, 1], // illegal
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // space
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // newline
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // semicolon
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // punctuation
  [3, 1, 3, 2, 3, 1, 3, 3, 1, 3, 1], // dot
  [3, 1, 3, 2, 3, 3, 1, 3, 3, 3, 1], // colon
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // plus
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // hyphen
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // digit
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // letter
  [3, 1, 3, 2, 1, 3, 3, 1, 1, 1, 1], // symbol
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // quote
  [3, 1, 3, 2, 3, 3, 3, 3, 3, 3, 1], // backslash
];

const fn init(table: &mut [(u64, u64); 256]) {
  let mut c = 0usize;
  while c <= 255 {
    let mut a = 0u64;
    let mut b = 0u64;
    let mut k = 0usize;
    while k < NUM_STATES {
      a |= ((STEP[GROUP[c] as usize][k] * 6) as u64) << (k * 6);
      b |= (FLAG[GROUP[c] as usize][k] as u64) << (k * 6);
      k += 1;
    }
    table[c] = (a, b);
    c += 1;
  }
}

static TABLE: [(u64, u64); 256] = {
  let mut table = [(0, 0); 256];
  init(&mut table);
  table
};
