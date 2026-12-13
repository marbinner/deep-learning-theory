---
type: result
summary: For any n distinct inputs in d dimensions and any labels on them, a two-layer ReLU network with 2n + d weights can represent that labelling exactly.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2017understanding]]"
locator: "Theorem 1"
about: ["[[Memorization of random labels]]", "[[Memorization capacity]]"]
review: draft
---

Let $x_1, \dots, x_n$ be distinct points in $\mathbb{R}^d$ and let $g$ be any real-valued function on them. There is a two-layer neural network with ReLU activations and $2n + d$ weights that outputs $g(x_i)$ at $x_i$ for every $i = 1, \dots, n$.

```quote
Theorem 1. There exists a two-layer neural network with ReLU activations and 2 n + d weights that can represent any function on a sample of size n in d dimensions.
```

> [!notation]
> - $g$ — an arbitrary real-valued function on the sample.
> - $a$ — the direction of the hidden units' weight vectors.
> - $A$ — the matrix of hidden-unit activations on the sample.

## Proof

The source proves the result in Appendix C, where the construction needs the $x_i$ distinct, so that the numbers $a^\top x_i$ can interleave with the biases. Choose $a \in \mathbb{R}^d$ and biases $b_1 < \dots < b_n$ so that:

$$b_1 < a^\top x_1 < b_2 < a^\top x_2 < \dots < b_n < a^\top x_n .$$

The hidden units compute $\max\{a^\top x - b_j, 0\}$, and the matrix $A$ with entries $A_{ij} = \max\{a^\top x_i - b_j, 0\}$ is lower triangular with a positive diagonal, hence invertible. Solving $A w = (g(x_1), \dots, g(x_n))$ for the output weights $w$ gives the required network.

## Remarks

- The construction has one hidden unit per training point, so its width is $n$. The source also proves a corollary for depth $k$: width $O(n/k)$ and $O(n+d)$ weights suffice.
- The theorem is about representation. It says that a setting of the weights exists; it does not say that stochastic gradient descent finds one. [[Deep networks fit random labels]] is the empirical statement that training does find such fits for standard architectures.