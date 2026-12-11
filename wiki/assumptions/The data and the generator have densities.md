---
type: assumption
summary: The distribution of the data and the distribution of the generator's samples both have densities on the data space.
axis: data
source: "[[goodfellow2014generative]]"
locator: "Section 4"
review: draft
---

The distribution of the data and the distribution of the generator's samples both have densities with respect to Lebesgue measure on the data space, so that the value of the game is an integral against those densities rather than a sum over atoms.

```quote
The generator $G$ implicitly defines a probability distribution $p_{g}$ as the distribution of the samples $G(\bm{z})$ obtained when $\bm{z}\sim p_{\bm{z}}$. Therefore, we would like Algorithm 1 to converge to a good estimator of $p_{\text{data}}$, if given enough capacity and training time. The results of this section are done in a non-parametric setting, e.g. we represent a model with infinite capacity by studying convergence in the space of probability density functions.
```

## Remarks

- This is the condition of the results in Section 4 of [[goodfellow2014generative]]: the optimal discriminator, the value at the optimum and the convergence proposition are all stated for distributions with densities, and the proofs write the value as an integral against them.
- It rules out a generator whose samples lie on a lower-dimensional set than the data, and data with atoms. When it fails because the supports are disjoint or lie on low-dimensional manifolds, [[arjovsky2017towards]] shows that the discriminator can be perfect, and that is the subject of [[The generator's gradient vanishes as the discriminator approaches its optimum]].
- The parametrization of the generator by a network does not by itself give a density; the assumption is about the distribution of the samples, not about how they are computed.
