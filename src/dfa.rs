
use crate::token::Token;

#[inline(never)]
pub fn next(
    u: u64,   // state prev output
    s: u64,   // state dfa
    n: usize, // state total chars consumed
    c: u8,    // char
    t: &[(u64, u64); 256]
  ) -> (
    u64,
    u64,
    usize,
    u64,
    bool,
  )
{
  let x = t[c as usize];
  let v = x.1.wrapping_shr(s as u32);
  let s = x.0.wrapping_shr(s as u32);
  let a = u & 1;
  let b = v & 2;
  let n = n + a as usize;
  let p = (a != 0) & (b != 0);
  (v, s, n, u, p)
}

pub fn scan(source: &[u8]) -> Box<[&[u8]]> {
  let table = &TABLE;
  let mut flags = 0;
  let mut state = 0;
  let mut count = 0;
  let mut last = 0;
  let mut out = Vec::new();
  for (i, &c) in source.iter().enumerate() {
    let x = next(flags, state, count, c, table);
    flags = x.0;
    state = x.1;
    count = x.2;
    let _ = x.3;
    if x.4 { out.push(&source[i - (count - last) .. i]); last = count; }
  }
  out.into_boxed_slice()
}

const NUM_STATES: usize = 11;
const NUM_BYTE_KINDS: usize = 15;

const A: u8 = 10;
const B: u8 = 11;
const C: u8 = 12;
const D: u8 = 13;
const E: u8 = 14;
const F: u8 = 15;

static BYTE_KIND: [u8; 256] = [
  0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  1, 9, D, 9, 9, 9, 9, 4, 4, 4, 9, 7, 4, 8, 5, 9,
  B, C, C, C, C, C, C, C, C, C, 6, 3, 9, 9, 9, 9,
  9, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A,
  A, A, A, A, A, A, A, A, A, A, A, 4, E, 4, 9, 9,
  4, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A,
  A, A, A, A, A, A, A, A, A, A, A, 4, 9, 4, 9, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

// BYTE KIND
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
// 9 - operator     ! # $ % & * / < = > ? @ ^ _ | ~
// A - letter       A ... Z a ... z
// B - zero         0
// C - digit        1 2 3 4 5 6 7 8 9
// D - quote        "
// E - backslash    \

// STATE
//
// 0 - init
// 1 - quote
// 2 - illegal
// 3 - comment
// 4 -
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

static STEP: [[u8; NUM_STATES]; NUM_BYTE_KINDS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [2, 1, 2, 3, 0, 2, 2, 2, 2, 2, 1], // illegal
  [0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 1], // space
  [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1], // newline
  [3, 1, 3, 3, 0, 3, 3, 3, 3, 3, 1], // semicolon
  [0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 1], // punctuation
  [5, 1, 5, 3, 0, 5, 5, 5, 8, 5, 1], // dot
  [6, 1, 6, 3, 0, 6, 6, 6, 6, 6, 1], // colon
  [7, 1, 7, 3, 0, 7, 7, 9, 8, 9, 1], // plus
  [7, 1, 7, 3, 0, 7, 7, 9, 8, 9, 1], // hyphen
  [9, 1, 9, 3, 0, 9, 9, 9, 8, 9, 1], // operator
  [9, 1, 9, 3, 0, 9, 9, 9, 8, 9, 1], // letter
  [8, 1, 8, 3, 0, 8, 8, 8, 8, 9, 1], // zero
  [8, 1, 8, 3, 0, 8, 8, 8, 8, 9, 1], // digit
  [1, 0, 1, 3, 0, 1, 1, 1, 1, 1, 1], // quote
  [0, A, 0, 3, 0, 0, 0, 0, 0, 0, 1], // backslash
];

static FLAG: [[u8; NUM_STATES]; NUM_BYTE_KINDS] = [
// 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A
  [3, 1, 1, 2, 2, 3, 3, 3, 3, 3, 1], // illegal
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // space
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // newline
  [2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1], // semicolon
  [3, 1, 3, 2, 2, 3, 3, 3, 3, 3, 1], // punctuation
  [3, 1, 3, 2, 2, 1, 3, 3, 1, 3, 1], // dot
  [3, 1, 3, 2, 2, 3, 1, 3, 3, 3, 1], // colon
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // plus
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // hyphen
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // operator
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // letter
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // zero
  [3, 1, 3, 2, 2, 3, 3, 1, 1, 1, 1], // digit
  [3, 1, 3, 2, 2, 3, 3, 3, 3, 3, 1], // quote
  [3, 1, 3, 2, 2, 3, 3, 3, 3, 3, 1], // backslash
];

const fn init_step(k: u8, c: u8) -> u8 {
  STEP[BYTE_KIND[c as usize] as usize][k as usize]
}

const fn init_flag(k: u8, c: u8) -> u8 {
  FLAG[BYTE_KIND[c as usize] as usize][k as usize]
}

const fn init(table: &mut [(u64, u64); 256]) {
  let mut c = 0;
  while c <= 255 {
    let mut a = 0u64;
    let mut b = 0u64;
    let mut k = 0;
    while k <= 10 {
      a |= ((init_step(k as u8, c as u8) * 6) as u64) << k * 6;
      b |= (init_flag(k as u8, c as u8) as u64) << k * 6;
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

// 0b01 - continue
// 0b10 - nil
// 0b11 - start
//
// emit when
// - a == start | continue
// - b == start | nil
//
// - ((a & 0b01) != 0) && ((b & 0b10) != 0)
