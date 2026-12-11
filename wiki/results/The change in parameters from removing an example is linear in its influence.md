---
type: result
summary: For a strongly convex objective, removing one training example changes the parameters by about minus one over the sample size times its influence.
rigor: heuristic
provenance: published
source: "[[koh2017understanding]]"
locator: "Section 2.1, the paragraph after Equation (1)"
assumes: ["[[Exact minimizer of the training objective]]", "[[The training objective is twice continuously differentiable]]", "[[Strong convexity of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Influence of a training example on the parameters]]"]
review: draft
---

Under the conditions of [[Upweighting a training example moves the minimizer by its influence function]], removing the training example $z$ from the sample is the same as upweighting it by $\varepsilon = -1/n$, because the objective is an average over the $n$ examples. Write $\hat\theta_{-z}$ for the minimizer of the training objective on the $n-1$ remaining examples. Then the change in the parameters is, to first order,

$$\hat\theta_{-z} - \hat\theta \approx -\frac{1}{n}\,\mathcal{I}(z),$$

where $\mathcal{I}(z)$ is the [[Influence of a training example on the parameters|influence]] of $z$.

```quote
Since removing a point $z$ is the same as upweighting it by $\epsilon=-\frac{1}{n}$,
we can linearly approximate the parameter change due to removing $z$ without retraining the model by computing
$\hat{\theta}_{-z}-\hat{\theta}\approx-\frac{1}{n}\mathcal{I}_{\text{up,params}}(z)$.
```

## Derivation

The source takes the derivative at zero upweighting, [[Upweighting a training example moves the minimizer by its influence function|minus the inverse Hessian times the gradient of the example]], and multiplies it by the change $\varepsilon = -1/n$ in the weight. This is the linear term of the change in the minimizer as a function of $\varepsilon$; the source does not bound the remainder. The same argument gives the change in a function of the parameters, such as the loss at a test example, by the chain rule.

## Remarks

- The source's $\hat\theta_{-z}$ is the minimizer of the sum of the losses on the remaining examples, while the objective here is their average; the two have the same minimizer, so the factor $-1/n$ is the source's.
- The approximation is a linear extrapolation from $\varepsilon = 0$ to $\varepsilon = -1/n$, not a derivative. It is the estimate that the [[Influence function estimate of leave-one-out influence]] computes.
- The source does not bound the error of the approximation.