---
type: result
summary: The influence of a coordinate on a Boolean function is the sum of the squared Fourier coefficients of the sets that contain that coordinate.
rigor: proved
kind: theorem
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Theorem 2.20"
about: "[[Fourier analysis of Boolean functions]]"
uses: ["[[Fourier expansion on the Boolean cube]]"]
assumes: ["[[Uniform Boolean inputs]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

For every $f:\{-1,1\}^{d}\to\mathbb{R}$ and every coordinate $i\in[d]$, the [[Influence of a coordinate on a Boolean function|influence]] of $i$ on $f$ is the sum of the Fourier weights of the sets that contain $i$:

$$\operatorname{Inf}_{i}[f]=\sum_{\substack{A\subseteq[d]\\ i\in A}}\widehat{f}(A)^{2}.$$

```quote
For $f:\{-1,1\}^{n}\to\mathbbm R$ and $i\in[n]$, $$\mathbf{Inf}_{i}[f]=\sum_{S\ni i}\widehat{f}(S)^{2}.$$ In other words, the influence of coordinate $i$ on $f$ equals the sum of $f$'s Fourier weights on sets containing $i$.
```

## Proof

In the source, by applying Parseval's identity to the Fourier expansion of the discrete derivative of $f$ in coordinate $i$, whose coefficients are the coefficients of $f$ on the sets that contain $i$ (Proposition 2.19).

## Remarks

- The source writes the input dimension as `n` and the set as `S`; this wiki writes them $d$ and $A$.
- For the parity function $\chi_{A}$, every coordinate in $A$ is pivotal on every input and every coordinate outside $A$ is never pivotal, so $\operatorname{Inf}_{i}[\chi_{A}]=1$ when $i\in A$ and $0$ otherwise (Example 2.30). A parity on $k$ coordinates therefore has total influence $k$, the largest value any Boolean function on those coordinates can have.
- The formula turns a combinatorial quantity, the probability that one coordinate matters, into a statement about where the Fourier weight lies.
