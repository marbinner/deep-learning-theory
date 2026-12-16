---
type: definition
kind: object
summary: The sub-probability mass function on finite binary strings that assigns a string of Kolmogorov complexity k the mass 2 to the minus k.
aliases: [Solomonoff prior]
source: "[[grunwald2004shannon]]"
locator: "Section 2.2.4"
review: draft
---

For a finite binary string $s$, let $C(s)$ be its [[Kolmogorov complexity (definition)|Kolmogorov complexity]]. The **universal prior** is the sub-probability mass function

$$\mathrm{u}(s) = 2^{-C(s)} .$$

Its total mass over all finite binary strings is at most one: the shortest programs form a prefix code, so the Kraft inequality applied to their lengths gives $\sum_s 2^{-C(s)} \le 1$. The source calls it the universal distribution and describes it as a rigorous form of Occam's razor.

```quote
By the fundamental
Kraft’s inequality, Theorem 1.2, we know that
if $l_{1},l_{2},\ldots$ are the code-word lengths of a prefix code,
then $\sum_{x}2^{-l_{x}}\leq 1$. Therefore,
since $K(x)$ is the length of
a prefix-free program for $x$,
we can interpret $2^{-K(x)}$
as a sub-probability mass function, and
we define ${\bf m}(x)=2^{-K(x)}$.
This is the so-called
universal distribution—a rigorous form of Occam’s razor.
```

> [!notation]
> - $\mathrm{u}$ — the universal prior: the sub-probability mass function $s \mapsto 2^{-C(s)}$ on finite binary strings.

## Remarks

- The source writes the object as `x` and the universal distribution as `{\bf m}(x)`; here the string is $s$ and the universal prior is $\mathrm{u}(s)$, because $x$ is an input vector and $m$ is a width throughout the wiki. The definition does not conflict with the source's use of $K$ for complexity: this wiki writes the complexity $C$, since $K$ is a kernel.
- The source also calls this object a universal distribution. Here it is called the universal prior to keep it apart from the statistical [[Universal distribution]] of minimum description length, which is a distribution over samples standing for a statistical model.
- The universal prior dominates every lower semi-computable sub-probability mass function up to a constant factor ([[The universal prior dominates every lower semi-computable distribution]]).
- The source notes that the universal prior is itself lower semi-computable, while $C$ is upper semi-computable but not computable and cannot in general be approximated in a practically useful sense.
