---
type: paper
title: "Communication Complexity (for Algorithm Designers)"
authors: [Tim Roughgarden]
year: 2016
venue: "Foundations and Trends in Theoretical Computer Science 11(3-4):217-404"
arxiv: "1509.06257"
doi: "10.1561/0400000076"
summary: "Lecture notes on two-party communication complexity and its use in algorithm design, covering deterministic and randomized protocols, rectangles, fooling sets and the lower bounds for Disjointness."
review: draft
---

## What it shows

- Sets up deterministic two-party protocols, their cost as the maximum number of bits sent over all inputs, and the communication complexity of a function as the minimum cost of a protocol that computes it (Section 4.2.1).
- Represents a function as a matrix whose rows are Alice's inputs and columns Bob's inputs, proves that the inputs generating a transcript of a deterministic protocol form a combinatorial rectangle (Lemma 4.1) and that every rectangle a protocol computes is monochromatic (Lemma 4.2), and deduces that the deterministic communication complexity is at least the logarithm of the number of monochromatic rectangles in a cover (Theorem 4.3 and Corollary 4.4).
- Defines a fooling set and proves that a fooling set of size $t$ gives a deterministic lower bound of $\log_2 t$ (Corollary 4.7), which yields a lower bound of $n$ for Equality and for Disjointness on $n$-bit inputs (Corollaries 4.5 and 4.8).
- Defines public-coin randomized protocols with two-sided error at most a constant and worst-case communication over inputs and coins (Section 4.3.1), states that all constant error probabilities in $(0,\frac{1}{2})$ give the same complexity up to a constant factor, and gives the distributional lower-bound method of Yao (Lemma 4.10).
- States the randomized lower bound for Disjointness, $\Omega(n)$ bits for $n$-bit inputs, due to Kalyanasundaram and Schnitger (1992) and Razborov (1992) (Theorem 4.11); and the one-way lower bound for Disjointness, $\Omega(n)$ in Theorem 2.1 and $\Omega(\min\{n,m\})$ in Theorem 2.2, even with randomization.

## Limits

- The notes are a course text for algorithm designers, not a research monograph: they say they will not prove hard results in the boot camp and omit some proofs, and they refer the reader to Kushilevitz and Nisan and Jukna for books and to surveys for more (Section 1.1 and Section 4.1).
- The randomized lower bound for Disjointness (Theorem 4.11) is stated with its attribution to Kalyanasundaram and Schnitger and to Razborov, and the notes discuss the hard distribution and proof strategy rather than reproducing the whole proof in the part read.
- The notes use `n` for the input length throughout; in this wiki the input length is written `N` because $n$ is the number of training examples.
