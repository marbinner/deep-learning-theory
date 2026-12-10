---
type: assumption
summary: Every coordinate of the gradient noise is a symmetric stable random variable with one tail index, so that for an index below two the noise has heavier tails than a Gaussian.
axis: algorithm
source: "[[simsekli2019tail]]"
locator: "Section 2, Eq. (7)"
review: draft
---

Every coordinate of the gradient noise of [[Stochastic gradient descent (definition)|stochastic gradient descent]] — the difference between the batch gradient and the gradient on the full sample — is a symmetric stable random variable with the same tail index $\alpha \in (0, 2]$ and a scale parameter that may depend on the current parameters. For $\alpha = 2$ the distribution is a centered Gaussian; for $\alpha < 2$ its density decays like a power law with exponent $\alpha + 1$ and its variance is infinite.

```quote
In this study, we make the following assumption on the stochastic gradient noise:

$\displaystyle[U_{k}(\mathbf{w})]_{i}\sim{\cal S}\alpha{\cal S}(\sigma(\mathbf{w})),\quad\forall i=1,\dots,n$

(7)

where $[v]_{i}$ denotes the $i$’th component of a vector $v$. Informally, we assume that each coordinate of $U_{k}$ is ${\cal S}\alpha{\cal S}$ distributed with the same $\alpha$ and the scale parameter $\sigma$ depends on the state $\mathbf{w}$.
```

> [!notation]
> - $\alpha$ — the tail index of the stable gradient noise: two for a Gaussian, below two for a heavy-tailed one.
> - $U$ — the gradient noise: the difference between the batch gradient and the gradient on the full sample, as in the source's $U_k$.

## Remarks

- The source writes the parameters as `w` and the batch size as `b`; the quote keeps them, and the statement above uses the wiki's $\theta$ and $B$.
- This is the standing hypothesis against which the Gaussian assumption ([[Batch gradient is a centered Gaussian]]) is the alternative: the two cannot both hold with $\alpha < 2$, since a finite variance forces $\alpha = 2$. The measurement behind it is [[The tail index of SGD noise stays below two at every batch size]].
- The assumption is what lets the source analyze [[Stochastic gradient descent (definition)|SGD]] as a stochastic differential equation driven by an $\alpha$-stable Lévy motion, whose jumps let the process leave a minimum without climbing over its walls; the metastability theorems it invokes are proved for the continuous-time process in one dimension, which the source lists as an open problem for the discretized process.
