# Implementing and optimizing the Semi-Global Matching (SGM) algorithm

## Motivation

For the [ASIP laboratory excercise](https://www.tu-braunschweig.de/eis/lehre/asip-lab) at my
university, we must implement the SGM algorithm in C for the Xtensa LX7 processor. Furthermore, we
are supposed to take advantages of its capabilites to perform additional optimization -- e.g. via
custom instructions, or so-called Tensilica Instruction Extensions (TIEs).

As such, it makes sense to do a full software implementation first to ensure I completely understand
everything. I choose Rust for this, as I'm very familiar with it. Also those couple lines of C code
I have already written using Tensilica's IDE for this processor was horrible -- outdated compilers,
average IDE support.

It would be really nice to do the final project in Rust also, but I believe that is quite unlikely
due to the missing support for custom hardware stuff.

## Plans

1. Implement SGM in safe Rust without std/alloc
2. Benchmark and optimize that implementation for x86_64
