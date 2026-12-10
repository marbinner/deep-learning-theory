---
type: conjecture
summary: For every Bayesian network with a linear readout and a Gaussian process limit, the leading correction to a hidden-layer observable's posterior average is a prior term plus a covariance term.
status: open
provenance: published
source: "[[zavatoneveth2022representation]]"
locator: "Section 3.1, Conjecture 1"
assumes: ["[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width to infinity with the sample size fixed]]", "[[A well-defined Gaussian process limit]]"]
independent-of: ["data", "target", "algorithm"]
about: ["[[Bayesian feature learning at finite width]]"]
review: draft
---

Consider a Bayesian network with a linear readout, [[Gaussian prior on the weights|independent Gaussian weights]], the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$, and a well-defined Gaussian process limit in [[width to infinity with the sample size fixed]]. Let $\mathcal{Z}$ be an observable of the hidden layers, that is, a function of the hidden activations and not of the readout weights, which tends in probability to a finite deterministic limit $\mathcal{Z}_\infty$ under the posterior in that limit, and let $K$ be the [[Posterior feature kernel of a Bayesian network|feature kernel]] of the last hidden layer.

Then the posterior cumulants of $\mathcal{Z}$ have asymptotic series in the inverse width in terms of its joint prior cumulants with $K$. In particular, the posterior average is

$$\bigl\langle \mathcal{Z} \bigr\rangle = \mathbb{E}[\mathcal{Z}] + \frac{c}{2}\sum_{i,j=1}^{n}\Bigl[\sigma_w^{-2}\, \Gamma^{-1} \frac{Y Y^\top}{c} \Gamma^{-1} - \Gamma^{-1}\Bigr]_{ij} \operatorname{Cov}\bigl(\mathcal{Z}, K_{ij}\bigr) + \cdots,$$

where $\Gamma = K_\infty + (\beta \sigma_w^2)^{-1} I$, the expectation and the covariance are taken over the prior, and the ellipsis stands for terms of higher order in the inverse width.

> [!notation]
> - $\mathcal{Z}$ — a hidden-layer observable: a function of the hidden activations that does not depend on the readout weights.
> - $\mathcal{Z}_\infty$ — its deterministic limit under the posterior as the width grows.
> - $c$ — the output dimension, the number of entries of a label $y$.
> - $Y$ — the $n \times c$ matrix of training labels, with $y_i^\top$ as its rows.
> - $\Gamma$ — the matrix $K_\infty + (\beta\sigma_w^2)^{-1}$ times the identity, where $K_\infty$ is the kernel of the last hidden layer in the Gaussian process limit.
> - $K_\infty$ — the deterministic limit of the feature kernel of the last hidden layer as the width grows.

```quote
Consider a BNN of the form (1), with posterior (3). Assume that this network admits a well-defined GP limit as discussed in §2.2. Let $O$ be a hidden layer observable, that is, a function of the hidden layer activations that is not a function of the readout weights $W_{d}$. Assume that $O$ tends in probability to a finite, deterministic limit $O_{\infty}$ under the posterior in the GP limit.

Then, the posterior cumulants of this observable admit well-behaved asymptotic series at large widths in terms of its joint prior cumulants with the postactiviation kernel $K^{(d-1)}$. In particular, the asymptotic expansion of the posterior mean $\langle O\rangle$ has leading terms
```

## Remarks

- The source calls this Conjecture 1 and proves no error bound: the perturbation series in Appendix B may not be a rigorous asymptotic series, and the source says its method gives no quantitative bounds on the width dependence of the terms.
- The source names two kinds of correction: the difference of the prior average of an observable from its infinite-width value, which does not depend on the outputs, and the covariance term above, which does. Only the second is representation learning, and for deep linear networks and one-hidden-layer networks the first vanishes exactly at every width.
- The factor $c$ is the output dimension, and the source notes that when $c/m$ does not tend to zero the infinite-width behaviour is not a standard Gaussian process.
- The correction depends on the outputs only through their Gram matrix, and the source says this is expected because the posterior is invariant under a simultaneous rotation of the output activations and the targets.