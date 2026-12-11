---
type: result
summary: "In iterative retraining on generated data mixed with a fixed fraction of real data, if the initial model is close enough and the synthetic fraction small, the retraining operator is a contraction and parameters converge geometricly fast."
rigor: proved
kind: theorem
provenance: published
source: "[[bertrand2024stability]]"
locator: "Theorems 1 and 2"
assumes: ["[[Recursive training on generated data]]"]
independent-of: [initialization, objective]
shows: []
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Let a generative model be retrained iteratively: each generation is trained on the real data plus $\lfloor \lambda n \rfloor$ synthetic samples drawn from the previous generation's model, by maximum likelihood, resuming from the previous iterate. Suppose the maximum log-likelihood has a strict local maximum $\boldsymbol{\theta}^\star$ at which the Hessian is locally strongly concave and locally Lipschitz, and suppose $\lambda(1 + \Lambda\varepsilon/\alpha) < 1/2$, where $\alpha$ is the strong concavity, $\Lambda$ the Lipschitz constant of the Hessian and $\varepsilon$ the distance of the initial model's distribution from the data distribution. Then the retraining operator is a contraction near $\boldsymbol{\theta}^\star$: its Jacobian has norm strictly below one, and the parameters converge to $\boldsymbol{\theta}^\star$ geometricly fast,

$$\lVert \boldsymbol{\theta}_t - \boldsymbol{\theta}^\star \rVert = \tilde{O}\left(\left(\frac{\lambda(\alpha + \varepsilon \Lambda)}{\alpha - \lambda(\alpha + \varepsilon \Lambda)}\right)^t \lVert \boldsymbol{\theta}_0 - \boldsymbol{\theta}^\star \rVert\right) .$$

With finite samples, under a generalization bound that vanishes with the sample size, the parameters stay within a neighborhood of the fixed point whose radius is the sum of the optimization error, the statistical error and a geometrically decaying term: the retraining does not diverge.

> [!notation]
> - $\boldsymbol{\theta}$ — the parameters of the generative model, as one vector.
> - $\varepsilon$ — the distance of the initial model's distribution from the data distribution, a measure of the quality of the initial model.
> - $\alpha$ — the strong concavity of the log-likelihood at its maximum.
> - $\Lambda$ — the Lipschitz constant of the Hessian of the log-likelihood near its maximum; the source writes it $L$, which the wiki reserves for depth.

```quote
#### Theorem 1 .

(Stability of Iterative Retraining)

Given $\boldsymbol{\theta}^{\star}$ as defined in Equation 7 that follows Assumptions 1 and 2,
we have that, if $\lambda(1+\frac{L\varepsilon}{\alpha})<\nicefrac{{1}}{{2}}$, then the operator norm of the Jacobian is strictly bounded by $1$, more precisely,

$$\|{\mathcal{J}}_{\boldsymbol{\theta}}{\mathcal{G}}^{\infty}_{\lambda}(\boldsymbol{\theta}^{\star})\|_{2}\leq\frac{\lambda(\alpha+\varepsilon L)}{\alpha-\lambda(\alpha+\varepsilon L)}<1\kern 5.0pt.$$
```

## Proof

The source proves Theorem 1 by bounding the operator norm of the Jacobian of the retraining operator at the fixed point, under its Assumptions 1 and 2 (local strong concavity and local Hessian Lipschitzness), and Theorem 2 by unrolling the contraction with the finite-sample generalization bound of its Assumption 3.

## Remarks

- The condition is on the proportion of synthetic data $\lambda$ and on the quality of the initial model $\varepsilon$: a small enough $\lambda$ always makes the Jacobian a contraction, and the source notes that a finite $\lambda$ is necessary, since with $\lambda = \infty$ (only generated data) the Gaussian model collapses (its Proposition 2).
- The result is about the idealised process in which each generation is trained exactly on the samples it is given; the finite-sample version adds a generalization bound as an assumption. The bounds are in terms of quantities of the analysis — $\alpha$, $\Lambda$, $\varepsilon$ — not of a trained network.
- The source reads this as its answer to the divergence claimed by [[shamailov2023curse]] and [[alemohammad2024self]]: with a sufficient fraction of fixed real data, stability is ensured without injecting fresh data, and the error does not necessarily diverge.
- The theorem says the process is stable; it does not say the fixed point is the true data distribution, nor how large the neighborhood is for a real model.
