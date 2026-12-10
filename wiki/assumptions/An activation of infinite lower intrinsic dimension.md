---
type: assumption
summary: The activation is a nonnegative continuous non-polynomial function with infinite lower intrinsic dimension, so that the space of functions the network computes keeps growing with every increase of the width.
axis: architecture
source: "[[venturi2019spurious]]"
locator: "Definition 5, Lemma 7"
review: draft
---

The activation $\varphi$ is a [[Continuous activation|continuous]] nonnegative function with infinite lower intrinsic dimension $\dim_\ast(\varphi) = \infty$: the space of functions the network computes keeps growing with every increase of the width, and no finite width exhausts it. The source's Lemma 7 says when this happens: for a continuous activation that is square integrable against the Gaussian weight, the lower intrinsic dimension is infinite exactly when $\varphi$ is not a polynomial.

> [!notation]
> - $\operatorname{dim}_{\ast}$ — the lower intrinsic dimension of the activation: the largest width at which the space of functions the network computes still grows with the width. The source writes it with the input dimension too, and this note leaves that argument out.

```quote
Let $\sigma$ be a continuous activation function such that $\sigma\in L^{2}(\mathbb{R},e^{-x^{2}/2}\,dx)$ and $n>1$. Then $\dim_{*}(\sigma,n)=\infty$ if and only if $\sigma$ is not a polynomial.
```

## Remarks

- The source writes the activation `σ` and the input dimension `n`; this note writes the activation $\varphi$, as the wiki does, and leaves the input dimension out of the symbol.
- Definition 5 of the source defines the lower intrinsic dimension as the largest width at which the space of functions the network computes still grows with the width; a finite lower intrinsic dimension is the minimum number of hidden neurons that represents any function of the space (its discussion after Definition 5).
- Lemma 7 makes the assumption concrete for the activations of interest: for a continuous activation that is square integrable against the Gaussian weight $\exp(-x^2/2)$ with input dimension $n > 1$, the lower intrinsic dimension is infinite exactly when $\varphi$ is not a polynomial, with no sign condition on $\varphi$. The list of activations the negative result covers is not Lemma 7's but [[venturi2019spurious]]'s Corollary 15, which adds its own conditions — input dimension $n \ge 2$, the square loss, and a nonnegative activation — and then names ReLU, softplus, sigmoid and the error function as falling under [[The two-layer network with infinite intrinsic dimension has arbitrarily bad spurious valleys]]; the nonnegativity is a hypothesis of Theorem 13, not of Lemma 7.