---
type: definition
kind: object
aliases: [AC0 class, AC^0]
summary: The languages decided by circuit families of constant depth and polynomial size with unbounded fan-in AND and OR gates.
source: "[[merrill2022saturated]]"
locator: "Definition 7"
review: draft
---

$\mathsf{AC}^{0}$ is the class of languages $A\subseteq\{0,1\}^{\star}$ for which there is a [[Circuit family|circuit family]] recognizing $A$ with unbounded fan-in AND and OR gates, size at most polynomial in the input length $N$, and depth $O(1)$, a constant independent of $N$. The family is non-uniform.

```quote
Definition 7 . $\mathsf{AC}^{0}$ is the set of languages $\mathcal{L}\subseteq\{0,1\}^{*}$ such that there exists a circuit family recognizing $\mathcal{L}$ with unbounded arity $\{\wedge,\vee\}$ gates, $\mathrm{poly}(n)$ size, and $\mathrm{O}(1)$ depth.
```

> [!notation]
> - $\mathsf{AC}^{0}$ — the class of languages decided by constant-depth, polynomial-size circuit families with unbounded fan-in AND and OR gates.
> - $A$ — a language: a set of bitstrings.

## Remarks

The source writes the input length as `n` and a language as `\mathcal{L}`; this note writes them as $N$ and $A$, because $n$ is the wiki's number of training examples and $\mathcal{L}$ is its training objective. The class has no threshold gates, and parity is not in it ([[merrill2022saturated]], Section 4).
