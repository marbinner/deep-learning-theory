---
type: assumption
summary: "The planted distribution is invariant under every relabeling of the coordinates of the observation, and the null is uniform (the graph and tensor cases) or Bernoulli with parameter gamma (the Boolean vector case)."
axis: data
source: "[[mao2026polynomial]]"
locator: "Conjecture 1.1"
review: draft
---

The observation is a distribution $\mu$ on a finite set that carries a group of relabelings of its coordinates — the permutations of the vertices of a graph on $M$ vertices, or of the coordinates of a $J$-tensor with $M$ values per mode, or of the coordinates of a vector in $\{\pm1\}^M$ — and the null distribution $\nu$ is a product distribution with identical marginals: the uniform distribution on the same set in the graph and tensor cases, and the Bernoulli product with parameter $\gamma$ in the Boolean vector case. The planted distribution $\mu$ is invariant under every relabeling: its law does not depend on the labeling of the coordinates.

```quote
Let $\mathbb{Q}_{n}$ be the uniform distribution on $\{0,1\}^{\binom{n}{2}}$, and let $\mathbb{P}_{n}$ be a distribution on the same space that is invariant under every relabeling of the $n$ vertices.
```

> [!notation]
> - $M$ — the problem size, which grows to infinity.
> - $N$ — the number of coordinates of the observation vector.
> - $J$ — the order of the tensor; the source writes it `k`, which this wiki reserves for a count.
> - $\mu$ — a probability distribution on the observation: the planted distribution.
> - $\nu$ — a probability distribution on the observation: the null distribution.
> - $\gamma$ — the parameter of the Bernoulli null in the Boolean vector case of [[hsieh2026rigorous]].
> - $\mathrm{Ber}(\gamma)$ — the Bernoulli distribution with parameter $\gamma$; the source writes it `\mathrm{Ber}(\gamma)`.

## Remarks

- The source writes the number of coordinates as `n` and the tensor order as `k`; this note writes $M$ and $J$, because $n$ is the number of training examples and $k$ is reserved in this wiki.
- The quote is the null and symmetry of the graph-valued conjecture of [[mao2026polynomial]], Conjecture 1.1 there, where the null is uniform; the tensor conjecture of [[buhai2025quasipolynomial]] (Conjecture 1.2) has the same shape over symmetric $J$-tensors on $\{0,1\}^M$, and Theorem 1.1 of [[hsieh2026rigorous]] has the Bernoulli product null $\mathrm{Ber}(\gamma)^M$ with an $S_M$-symmetric planted distribution over $\{\pm1\}^M$.
- The source of [[mao2026polynomial]] explains each of the two conditions and the constant noise rate of the conjectures that hold under it: without the relabeling invariance, efficient decoding of a suitable binary linear code gives a direct counterexample; the uniform null rules out the polynomial-time distinctions that the largest eigenvalue gives for non-product nulls in matrix models and robust subspace recovery (Section 1.1 of [[mao2026polynomial]]). The source does not claim either condition alone suffices.