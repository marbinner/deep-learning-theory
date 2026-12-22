---
type: result
summary: "In phase retrieval with independent input coordinates, online SGD that starts on a coordinate axis has overlaps that do not follow the Gaussian limit whenever the fourth moment is not three, for all but at most one learning-rate constant."
rigor: proved
kind: proposition
provenance: published
source: "[[gheissari2025universality]]"
locator: "Proposition 5.1"
assumes: ["[[Class means plus independent noise coordinates with many moments]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Phase retrieval (definition)]]", "[[Squared loss]]"]
models: ["[[Phase retrieval]]", "[[Single-index models]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Train $\theta$ by online SGD with $\eta = c_\eta/d$ on the squared error between $(x^\top\theta)^2$ and $(x^\top\theta^\star)^2$, where $\theta^\star$ has all coordinates equal to $1/\sqrt d$. The coordinates of $x$ are independent draws from one distribution with mean zero, variance one, all moments finite and a fourth moment different from three. Start at $\theta_0 = (1, 0, \dots, 0)$.

For all values of $c_\eta > 0$ except at most one, the inner products of $\theta$ and $\theta^\star$ do not follow the limit that they have for standard Gaussian inputs.

```quote
For all except at most one value of $c_{\textsc{lr}}>0$, one has that if the initialization is $\theta_{0}=e_{1}$, then the summary statistics $\mathbf{G}=(\theta,\theta_{*})^{\top}(\theta,\theta_{*})$ do not follow the limit that they do if the feature distribution was i.i.d. $\mathcal{N}(0,1)$.
```

> [!notation]
> - $\theta^\star$ — the planted vector of phase retrieval.

## Proof

Section 5.1 of the source. At the start the drift of $\lVert\theta\rVert^2$ under the population gradient contains the fourth moment of one input coordinate. It changes by a small amount in the first few steps per dimension, so the paths separate. For one learning rate the noise correction might cancel the difference.

## Remarks

- For Gaussian inputs only the inner products at the start matter. Here two starts with the same inner products have different limits, because one is spread over the coordinates and the other is not.
- It shows that the condition [[Weights, teachers and class means spread over the coordinates]] cannot be dropped from [[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]].
