---
type: assumption
summary: The activation of a multiscale single-index model has zero mean and unit second moment under the standard normal distribution, and its derivative has a non-zero mean.
axis: [target, architecture]
source: "[[bruna2026multiscale]]"
locator: "Assumption 2.1"
models: ["[[Multiscale single-index model]]"]
review: draft
---

The activation $\varphi$ that the target and the student share satisfies, for a standard normal variable $G$,

$$\mathbb{E}[\varphi(G)] = 0, \qquad \mathbb{E}[\varphi(G)^2] = 1, \qquad \mathbb{E}[\varphi'(G)] = \mathbb{E}[G\,\varphi(G)] \neq 0 .$$

The last condition says that the first Hermite coefficient of the activation is not zero. Seen as the link of a single-index target, the activation then has [[Information exponent|information exponent]] one.

> [!notation]
> - $G$ — a standard normal random variable.

```quote
Let $G\sim N(0,1)$. We assume

$$\mathbb{E}\phi(G)=0,\qquad\mathbb{E}\phi(G)^{2}=1,\qquad\kappa:=\mathbb{E}\phi^{\prime}(G)\neq 0.$$ (A1)

[...]

In the language of Ben Arous et al. [5], non-degeneracy corresponds to the case where the information exponent of $\phi$ is $1$.
```

## Remarks

- The source writes the activation as `φ` and the mean of its derivative as `κ`.
- A centred and rescaled GELU satisfies the condition, and is the activation of the experiments of both papers on the model. The second Hermite polynomial does not, since the mean of its derivative is zero.
- When the activation differs between levels, as in [[dai2026multiscale]], each has a non-zero first Hermite coefficient.
- How smooth the activation has to be differs between the results, and each result says it.
- The condition is close to [[Smooth centered activation with nonzero linear Hermite coefficient]], which also bounds three derivatives and does not fix the second moment.
