---
type: assumption
summary: The input dimension grows without bound, the network has polynomial size in it, and the algorithm may take a number of steps that is not polynomial.
axis: regime
source: "[[abbe2019provable]]"
locator: "Theorem 1"
review: draft
---

The number of input coordinates $d$ tends to infinity. The network has polynomial size in $d$, and the algorithm may run for up to $c_{\mathrm{p}}^{-1/24}$ steps, which for parities is $2^{d/24}$ and is not polynomial in $d$. The statement is asymptotic: it says that for all sufficiently large $d$ the algorithm fails, and it says nothing about a fixed dimension.

```quote
Let $\epsilon>0$, and $P_{\mathcal{F}}$ be a probability distribution over functions with a cross-predictability of $\mathrm{c_{p}}=o(1)$. For each $n>0$, let $(f,g)$ be a neural net of polynomial size in $n$ such that each edge weight is recorded using $O(\log(n))$ bits of memory. [...] For all sufficiently large $n$, this algorithm fails at learning functions drawn from $P_{\mathcal{F}}$ with accuracy $1/2+\epsilon$.
```

> [!notation]
> - $c_{\mathrm{p}}$ — the cross-predictability of the target distribution: the expected squared correlation between two independently drawn targets.

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$, and writes $n$ for the number of training examples.
- The worst-case hardness result of [[livni2014computational]] states its lower bound for every dimension $d$, with a number of neurons that grows as $d$ grows ([[Number of neurons growing without bound]]).
