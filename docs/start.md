# Start here

An original reading companion to Paul Graham’s *On Lisp* (Prentice Hall, published 1993, ISBN 0-13-030552-9). It follows the [author’s digital edition](https://www.paulgraham.com/onlisptext.html), which reproduces the printed text but omits nine figures, through 25 chapters and the Packages appendix. Code and diagrams here are original. The Python and Rust labs are small models, not Common Lisp runtimes.

![Macro expansion and evaluation happen at distinct stages](../images/stages.svg)

## How to use the guide

Read a chapter through the [chapter index](../CHAPTERS.md), then trace its worked example before opening the corresponding answer. When studying macros, separate input syntax, generated syntax, and runtime effects. Before adding a macro, ask whether an ordinary function already expresses the abstraction.

## Expansion lab

Compare an original toy expansion with its intended meaning. The staged expansion uses a **fresh binding** to avoid capture while evaluating a side-effectful operand once. Inspect the generated tree independently from the result. Neither port calls the host language's evaluator.

- [Python source](../examples/python/expansion.py)
- [Rust source](../examples/rust/expansion.rs)

## Search lab

Explore a finite decision space with branch-local state and pruning. Compare every result against an independent exhaustive oracle. Unlike a general continuation implementation, the lab has an explicit finite search and no host-language stack capture.

- [Python source](../examples/python/search.py)
- [Rust source](../examples/rust/search.rs)
