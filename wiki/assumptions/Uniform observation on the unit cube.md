---
type: assumption
summary: "The null observation is uniformly distributed on the unit cube."
axis: data
source: "[[holmgren2020counterexamples]]"
locator: "Theorem 3.1"
review: draft
---

Under the null hypothesis, the observation is uniformly distributed on the unit cube $[0,1]^N$, where $N$ is the number of coordinates.

```quote
We first give a counterexample that refutes Conjecture 2.1 in the case $\Omega=\mathbb{R}$.

[...]

The following holds for infinitely many $n$. Let $\Omega=\mathbb{R}$, and $\nu=\mathrm{Unif}([0,1]^{n})$. There exists a distribution $\mu$ on $\Omega^{n}$ such that $\mu$ is $S_{n}$-invariant (with $k=1$) and $\Omega(n)$-wise independent with respect to $\nu$, and for some constant $\delta>0$ there exists a polynomial-time computable test distinguishing $T_{\delta}\mu$ and $\nu$ with probability $1-o(1)$.
```

> [!notation]
> - $N$ — the number of coordinates of the observation vector.

## Remarks

- The source writes the number of coordinates as `n` and the alphabet as `\Omega=\mathbb{R}`; this note writes $N$ for the number of coordinates, because $n$ is the number of training examples in this wiki.
