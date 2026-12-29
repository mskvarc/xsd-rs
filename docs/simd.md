# The SIMD code of `xsd-rs`

This page is for people who want to read, judge or change the SIMD code. It assumes that you know roughly what a vector, a mask and a byte shuffle are. If you don't, the [short version](../README.md#what-makes-it-fast) is a better start.

## What it is built for

Most literals are short. Of 38,203 different ones from [a month of earthquakes and a list of towns](benchmarks.md#texts-that-i-never-tuned-for), 80% have 16 bytes or fewer, and 98% have 32 or fewer. All of their dates have a year with four digits, and no number has more than 19 digits. The code has three rules that fit such text.

- A kernel only knows the usual form of a literal. For a date or a number, it answers with the value, or it says that it doesn't know. For other text, it says how far the allowed characters go.
- If a kernel doesn't know, the [scanner](../src/scan.rs) reads the text again from the start. It knows the whole grammar, and errors come from it. For a duration they can also come from code without vectors. So no error depends on the CPU. A mistake late in a date or a number costs time, because the text is read twice.
- Characters are tested without a loop over single bytes at the end. From 4 to 16 bytes, a text goes through one block with zeros behind it. A longer one is read in blocks, and the last block overlaps the one before.

## Characters

Names, tokens and strings allow certain bytes, and a name can have letters of any script. A class of bytes is written as a list of ranges, and the compiler turns the list into comparisons and into two tables.

```text
allowed = low[b & 15] & high[b >> 4]
```

A byte `b` is allowed if the result isn't zero. That is two shuffles and an `and` for any class. Each bit stands for a set of low halves, and there is room for eight sets. An `NCName` in every script needs nine, but one of them is the union of two others, so eight bits are enough.

A few comparisons are as quick as the two shuffles, so a simple class uses them at every level. SSE2 has no byte shuffle and always compares. A class can also forbid a pair of neighbours, such as two spaces in a row in a `token`.

Beyond ASCII, the first byte of a character decides whether a name can have it. Where it can't decide, the character is looked at on its own.

## Dates and times

In a `dateTime`, everything from the last digit of the year to the last digit of the second has a fixed place. That is 16 characters, and one vector holds them.

```text
text     6-11-29T01:01:22
form     0-00-00T00:00:00
digits   6011029001001022
numbers    11 29 01 01 22
```

An `xor` with the form leaves the values of the digits, and a zero for every separator. Ten times each byte plus its neighbour gives all numbers of two digits at once. The bytes and the numbers are then compared with the largest ones that the form allows. The start of the year, the fraction and the offset are read on their own.

A `date` and a `time` work in the same way. Whether the month has that day depends on the year, so it is tested afterwards.

## Numbers

Reading a number takes no vectors. Eight characters fit in a register of 64 bits, and the steps are the same on every target. After an `xor` with eight times the character `0`, one step tests all digits.

```text
all   = d | (d + 0x0606060606060606)
wrong = all & 0xF0F0F0F0F0F0F0F0
```

Three multiplications join the eight digits to a number. If there is a point, the digits before it move by one byte and take its place. A longer number is read as two or three words that overlap.

One to three digits have code of their own, and so have exactly four and eight, as in a year or in a day without hyphens. If all numbers of a column have the same length, the CPU learns it.

Durations are read without vectors too, because their parts have no fixed places.

## Binary data

Hexadecimal digits are read and written with vectors, and Base64 is written with them. Reading Base64 is left to the [`base64-simd`](https://crates.io/crates/base64-simd) crate. If you only validate the text, the code for characters tests it.

## Instruction sets

| Target | Kernels | Vector |
|---|---|--:|
| x86-64 | AVX2 | 32&nbsp;bytes |
| x86-64 | SSSE3 | 16&nbsp;bytes |
| x86-64 | SSE2 | 16&nbsp;bytes |
| AArch64 | NEON | 16&nbsp;bytes |
| All others | [Portable code](../src/kernel/portable.rs) | none |

Every x86-64 CPU has SSE2. `xsd-rs` asks the CPU once what else it has, also without `std`, and keeps the answer in an atomic. A build for `x86-64-v3` never asks.

Looking up that answer takes about as long as testing 64 bytes, so dates and most short texts stay with SSE2. The higher levels test characters from 32 bytes on, and from four for a class with many ranges, such as names beyond ASCII. They also write Base64 from 12 octets on. Hexadecimal digits use AVX2 from 32 octets on.

32-bit x86 and WebAssembly run the portable code. `--cfg xsd_level="portable"` selects it on every target. On x86-64, `"sse2"`, `"ssse3"` and `"avx2"` name the highest level that may be used, for tests and measurements.

## Why the `unsafe` code is sound

The crate allows `unsafe` only in [the kernels](../src/kernel).

- AVX2 and SSSE3 each have a type, and only the code that asks the CPU makes a value of it. Having that value is the proof that the instructions may run.
- A vector is loaded from a reference to an array of its size, and stored to one. So no kernel reads or writes outside its text. On Unix, a test also places texts next to pages that can't be read.
- Text that a kernel makes is always ASCII. Most writers clear the highest bit of every byte, and the others can only make the characters of their alphabet.
- Every vector kernel is compared with the portable code, at each level that the CPU has. A release build tries every byte at every place of texts up to 400 bytes, and a debug build a sample. Miri runs the kernels for x86-64, but it can't run those for NEON.

## What didn't work

- Reading Base64 in the crate itself. On an M3 Max, that took fewer instructions for long text, and more from 36 to 56 characters. With AVX2, it took more from 40 characters on.
- Reading the end of a `dateTime` without a branch on its form. If all texts of a column end in the same way, the CPU learns that branch. Without it, each of them took 2 to 11 cycles longer on the M3 Max.
- Vectors for writing the digits of a number. Moving the number into a vector and back takes longer than the vector saves. A Core i9-9980HK took 1.1 to 1.4 times as many cycles, and the M3 Max gained nothing.
- A vector for one to three bytes. A single byte took 84 instructions that way, and it takes 21 without one.
- A level between SSSE3 and AVX2, such as SSE4.2. No kernel gained from it.
