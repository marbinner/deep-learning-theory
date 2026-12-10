---
type: paper
title: "Computational Complexity: A Modern Approach"
authors: [Sanjeev Arora, Boaz Barak]
year: 2009
venue: "Cambridge University Press"
doi: 10.1017/CBO9780511804090
url: "https://theory.cs.princeton.edu/complexity/book.pdf"
summary: A textbook of computational complexity whose chapters on Boolean circuits define circuit families, P/poly, NC and AC, and prove that parity is not in AC0.
review: draft
---

## What it shows

- Chapter 6 defines a Boolean circuit as a directed acyclic graph of input, output and gate nodes, defines its size as the number of nodes, and defines circuit families, the class `SIZE(T(n))` of languages decided by a `T(n)`-sized family and the class `P/poly` of languages decided by polynomial-sized families (Definitions 6.1, 6.2 and 6.3).
- The same chapter defines the depth of a circuit as the length of the longest directed path from an input node to the output node, and the classes `NC^i` and `AC^i`: logspace-uniform families of polynomial size with depth `O(log^i n)`, for bounded and for unbounded fan-in gates (Definitions 6.21 and 6.22).
- Chapter 13 proves that parity is not in `AC0`: the parity function on `n` bits cannot be computed by a constant-depth, polynomial-size circuit family of unbounded fan-in AND, OR and NOT gates (Theorem 13.1).

## Limits

This is a textbook, so it states known results and proves a selection of them rather than reporting new ones. The text read for this note is the authors' web draft of 8 January 2007, which the publisher's edition of 2009 supersedes; theorem and definition numbers are those of the draft. The draft does not define `TC0`, which the wiki takes from [[merrill2022saturated]].
