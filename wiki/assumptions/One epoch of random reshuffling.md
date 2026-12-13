---
type: assumption
aliases: [Random reshuffling, RR, Reshuffled sampling without replacement]
summary: One epoch of random reshuffling visits each of the n training examples exactly once, in a uniformly random order drawn anew at the start of every epoch.
axis: algorithm
source: "[[liu2026why]]"
locator: "Section 1"
review: draft
---

**Random reshuffling** (RR) draws a uniformly random permutation $\varrho$ of the $n$ sample indices at the start of every epoch and visits the samples exactly once in that order: an epoch is the product of the $n$ steps

$$x_{n} = \left(I - \alpha M_{\varrho(n)}\right) x_{n-1} = \left(\prod_{i=0}^{n-1} \left(I - \alpha M_{\varrho(n-i)}\right)\right) x_{0},$$

one step per example, each with the same constant step size $\alpha$. Sampling is without replacement: within an epoch no example is revisited, and the order is redrawn at the start of the next. The comparison with [[Stochastic gradient descent (definition)|SGD]] with replacement that the wiki records under this condition is made after the same number of component-gradient evaluations, one epoch of reshuffling against $n$ steps of SGD.

```quote
This alternative sampling scheme, known as random reshuffling (RR), divides the training procedure into many epochs. At the beginning of each epoch, the sample indices are randomly reshuffled and then visited exactly once in the resulting order. [...] In contrast, one epoch of RR yields $x_{n}=\left(I-\alpha M_{\sigma(n)}\right)x_{n-1}=\left(\prod_{i=0}^{n-1}\left(I-\alpha M_{\sigma(n-i)}\right)\right)x_{0}$, where $\sigma$ is a uniformly random permutation of $[n]$ .
```

> [!notation]
> - $\varrho$ — the uniformly random permutation of the sample indices that orders one epoch of reshuffling; the source writes `σ`.
> - $M_i$ — the symmetric curvature matrix of the $i$-th component of the quadratic finite sum, between zero and the identity.
> - $\alpha$ — the constant step size that multiplies each component's curvature matrix.

## Remarks

- The condition differs from [[One-pass SGD]], in which the examples are independent draws from the data distribution and are never revisited: here the sample is finite and fixed, and every epoch visits every example exactly once. A finite training set used for several epochs is the different setting that [[One-pass SGD]] names.
- The epoch is the unit of the comparison: the expected update operator of one epoch is averaged over the $n!$ orders, and the theorems below compare it with $n$ steps of SGD with replacement.
- The source writes the permutation `σ`, the step size `α` and the component matrices `M_{i}`; this wiki writes $\sigma$, $\alpha$ and $M_i$.