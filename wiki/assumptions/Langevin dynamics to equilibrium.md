---
type: assumption
summary: The parameters are sampled from the equilibrium of Langevin dynamics on the training objective, so the posterior of the trained model is the one Bayesian inference with a Gaussian prior gives.
axis: algorithm
source: "[[rubin2024grokking]]"
locator: "Section 2.3"
review: draft
---

Let the training objective be $\mathcal{L}(\theta)$, the loss on the training sample plus a penalty $\lambda \lVert \theta \rVert^2 / 2$, let the parameters follow the Langevin equation of the source — the gradient flow of $\mathcal{L}$ plus a white noise of strength $\sigma_{\mathrm{L}}$, whose components at two different times are uncorrelated and whose entries are independent — and let the statement be about the equilibrium of that dynamics. The source says that the posterior this protocol induces coincides with the posterior of Bayesian inference with a Gaussian prior on the weights, fixed by the covariance the dynamics keeps, and measurement noise of variance $\sigma^2$; its analysis is of that equilibrium, not of a trajectory at a finite time.

```quote
In both cases, we consider networks that are trained with MSE loss to equilibrium using Langevin dynamics via algorithms such as Durmus & Moulines (2017); Neal et al. (2011). [...] The posterior induced by the above training protocol coincides with that of Bayesian inference with a Gaussian prior on the weights defined by the above covariance and measurement noise $\sigma^{2}$ Naveh et al. (2021).
```

> [!notation]
> - $\sigma_{\mathrm{L}}$ — the magnitude of the noise of the Langevin dynamics; the source writes it `\sigma`.

## Remarks

- The assumption says what the state of the trained model is, not how long training took. A statement under it is a statement about the equilibrium of the parameters, and a finite-time run is not covered by it.
- The penalty and the prior are not free: the source fixes the strength of the weight decay of the output layer so that, with no data, the squares of the output weights average to a constant over the width, and fixes the covariance of the input-layer weights to a constant over the input dimension (Section 2.3).
- Gradient flow is a different condition on the same part of the setup — the source trains to equilibrium with Langevin dynamics and never takes the noise to a limit; see [[Gradient flow (definition)]].