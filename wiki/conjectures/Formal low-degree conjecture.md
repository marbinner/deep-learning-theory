---
type: conjecture
summary: "Hopkins's formal low-degree conjecture that no polynomial-time test distinguishes a resampled symmetric planted distribution from a product null when its low-order marginals nearly match the null."
status: refuted
provenance: published
source: "[[holmgren2020counterexamples]]"
locator: "Conjecture 2.1"
assumes: []
uses: ["[[Resampling noise operator]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: []
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Let $\mathcal{A}$ be a finite set or $\mathbb{R}$, let $k\ge1$ be a fixed integer, and let $M\ge1$ with $N=\binom{M}{k}$. Let $\nu$ be a product distribution on $\mathcal{A}^N$ and let $\mu$ be another distribution on $\mathcal{A}^N$. Suppose that $\mu$ is invariant under permutations of the $M$ base coordinates and is $(\log M)^{1+\Omega(1)}$-wise almost independent with respect to $\nu$, in the sense of the conjecture as stated by [[holmgren2020counterexamples]]. Then for every $\delta>0$ no polynomial-time computable test distinguishes $T_\delta\mu$ and $\nu$ with probability $1-o(1)$: for every such test there is $\delta'>0$ such that for every sufficiently large $M$, the average of its two correct-classification probabilities is at most $1-\delta'$ (equivalently, the average of its two error probabilities is at least $\delta'$).

```quote
#### Conjecture 2.1 .

Let $\Omega$ be a finite set or $\mathbb{R}$, and let $k\geq 1$ be a fixed integer. Let $N=\binom{n}{k}$. Let $\nu$ be a product distribution on $\Omega^{N}$. Let $\mu$ be another distribution on $\Omega^{N}$. Suppose that $\mu$ is $S_{n}$-invariant and $(\log n)^{1+\Omega(1)}$-wise almost independent with respect to $\nu$. Then no polynomial-time computable test distinguishes $T_{\delta}\mu$ and $\nu$ with probability $1-o(1)$, for any $\delta>0$. Formally, for all $\delta>0$ and every polynomial-time computable $t:\Omega^{N}\to\{0,1\}$ there exists $\delta^{\prime}>0$ such that for every large enough $n$,

$$\frac{1}{2}\mathop{\mathbb{P}}_{x\sim\nu}(t(x)=0)+\frac{1}{2}\mathop{\mathbb{P}}_{x\sim T_{\delta}\mu}(t(x)=1)\leq 1-\delta^{\prime}.$$
```

> [!notation]
> - $M$ — the number of base coordinates, whose $k$-tuples index the $N$ coordinates of the observation.

## Remarks

- The source attributes the conjecture to Hopkins's PhD thesis (Conjecture 2.2.4 there) and states it as Conjecture 2.1. The source writes the number of base coordinates as `n`; this note writes $M$, because $n$ is the number of training examples in this wiki.
- The conjecture is refuted in the real-valued case by [[Real-valued counterexample to the formal low-degree conjecture]]. The source also gives a binary counterexample showing that the permutation-invariance assumption cannot be dropped (Theorem 3.4 of [[holmgren2020counterexamples]]).
- The source proposes modifying the conjecture for real-valued observations by replacing the resampling noise operator with one that adds noise to every coordinate (Remark 3.3 of [[holmgren2020counterexamples]]).
