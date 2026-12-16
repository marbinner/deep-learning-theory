---
type: result
summary: For every k, at most 2^k finite binary strings have Kolmogorov complexity at most k, so at most a fraction 2^{k-N} of the strings of length N do.
rigor: proved
kind: proposition
provenance: published
source: "[[grunwald2004shannon]]"
locator: "Section 2.2.2"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Kolmogorov complexity]]"]
review: draft
---

For every integer $k \ge 0$, at most $2^k$ finite binary strings $s$ have $C(s) \le k$ under [[Kolmogorov complexity (definition)|Kolmogorov complexity]]. Consequently, for every length $N$, the fraction of the $2^N$ binary strings of length $N$ with $C(s) \le k$ is at most $2^{k-N}$; in particular, for every fixed integer $c \ge 0$, the fraction of strings of length $N$ with $C(s) \le N - c$ is at most $2^{-c}$. Every finite binary string $s$ of length $N$ has $C(s) \le N + O(1)$.

```quote
On the other hand, for all $x$, there exists a program ‘print $x$;
halt’. This shows that for all $K(x)\stackrel{{\scriptstyle{}_{+}}}{{<}}l(x)$. As was previously noted, for any prefix code,
there are no more than $2^{m}$ strings $x$ which can be described by
$m$ or less bits. In particular, this holds for the prefix code $E^{*}$
whose length function is $K(x)$. Thus, the fraction of strings $x$ of
length $n$ with $K(x)\leq m$ is at most $2^{m-n}$: the overwhelming majority
of sequences cannot be compressed by more than a
constant.
```

> [!notation]
> - $N$ — the length in bits of the finite binary strings being counted.
> - $c$ — a fixed number of bits by which the length of a string exceeds its complexity, in the tail bound.

## Proof

The source derives the count from the prefix-freeness of the programs of the reference machine and the Kraft inequality (its Theorem 1.2). The halting programs of a prefix machine form a prefix-free set, so the code words of length at most $k$ have total Kraft weight at least $2^{-k}$ times their number, which is at most one; hence there are at most $2^k$ of them. Dividing by the $2^N$ binary strings of length $N$ gives the fraction $2^{k-N}$.

## Remarks

- The source writes the number of bits as `m`, the string as `x` and its length as `n`; here they are $k$, $s$ and $N$, because $m$ is a width, $x$ an input vector and $n$ the number of training examples throughout the wiki.
- The result is a counting statement about all finite strings: the average complexity of strings of length $N$ is at least $N$ minus a constant, and the source notes that a string drawn by independent fair coin tosses has complexity about its length with overwhelming probability.
- It gives the sense in which most finite strings are incompressible: a fraction at most $2^{-c}$ of the strings of length $N$ have complexity at most $N - c$.
