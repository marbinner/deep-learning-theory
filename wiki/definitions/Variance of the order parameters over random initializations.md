---
type: definition
kind: quantity
aliases: [Seed-to-seed variance of a network observable]
summary: The variance, over the random initialization of the weights, of an observable of a trained network — a prediction, a kernel, a training error — at a fixed dataset and time.
source: "[[bordelon2023dynamics]]"
locator: "Section 4, Eq. (3) and Appendix D.3"
review: draft
---

Let a network be trained from a random initialization of its weights, and let $O$ be an observable of the trained network: its output at an input, one entry of its [[Feature and gradient kernels|feature or gradient kernel]], a training error. The **variance of $O$ over random initializations** is the variance of $O$ across independent draws of the initialization, at a fixed training set, a fixed training rule and a fixed time:

$$\operatorname{Var}_{\theta_0}\bigl(O(\theta_t)\bigr),$$

with $\theta_0$ the initial parameters and $\theta_t$ the parameters they lead to. Its square root is the seed-to-seed spread of the observable: how much two training runs that differ only in their random seed disagree about $O$. The source computes it for the order parameters of the mean-field action through the propagator $\Sigma$ of [[The covariance of a finite-width network's order parameters over random initializations falls with the width|the covariance result]], to leading order in the inverse width.

```quote
Lastly, we combine the previous two observations to reason about the scaling of the order parameter covariance over initializations. We note that the leading covariance of the order parameters over random initializations is also given by the propagator: $\text{Cov}(\bm{q})\sim\frac{1}{N}\bm{\Sigma}+\mathcal{O}(N^{-2})$
```

## Remarks

- This is the quantity the page [[Randomness of learned features at finite width]] asks about, measured at the level of the network's predictions and kernels; the page's question is when it shrinks with the width and when the runs still select different features.
- It differs from the [[Posterior predictive variance]], which is a variance over a posterior distribution on the parameters at a fixed network, and from the variance of the SGD noise, which is a variance over the batches of one run. This one is over the initialization alone, at a deterministic training rule.