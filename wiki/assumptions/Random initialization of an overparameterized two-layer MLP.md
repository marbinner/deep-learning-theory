---
type: assumption
summary: "The module is a two-layer MLP with far more parameters than the training sample, its weights are drawn at random before training, and it is trained with gradient descent."
axis: initialization
source: "[[xu2019whatchan]]"
locator: "Theorem 3.5"
review: draft
---

The module is an overparameterized two-layer MLP — its width is far larger than the sample size, so the neural tangent kernel analysis of [[arora2019fine]] applies — its weights $\theta_0$ are drawn from a random distribution before training, and it is trained by gradient descent to a sufficient number of iterations. The theorem is stated for this initialization and nothing about the bound is claimed for a module initialized otherwise.

```quote
(Sample complexity for overparameterized MLP modules). [...] Let $\mathcal{A}$ be an overparameterized and randomly initialized two-layer MLP trained with gradient descent for a sufficient number of iterations. [...]
```

## Remarks

- The source does not name the distribution the weights are drawn from; what it fixes is that the initialization is random and the width overparameterized, which is the pair the kernel analysis of Theorem 6.1 of [[arora2019fine]] needs.
- It is one condition of the setting of [[Better alignment of an MLP module with a polynomial target grows with its degree]] and of the corollary [[An MLP's sample complexity bound for a pairwise quadratic target is quadratic in the number of objects larger than a GNN's]], which leans on that bound; Theorem 3.6, which holds for any learning algorithm satisfying its three assumptions, does not need it.