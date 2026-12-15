---
type: definition
kind: procedure
axis: algorithm
summary: The posterior predictive of a Gaussian linear regression model is computed in closed form rather than sampled.
source: "[[zhang2024if]]"
locator: "Appendix C.1"
review: draft
---

**Exact Gaussian posterior inference** computes the posterior predictive distribution of a Bayesian linear regression model with a Gaussian likelihood and a Gaussian prior in closed form, using the standard Gaussian conditioning identities, rather than by approximate sampling.

```quote
In our experiment, the likelihood model and the prior model are defined differently for the four settings in Figure 1. To enable exact inference, both the likelihood and the prior are Gaussian, which gives a closed-form solution for the posterior predictive. This choice also provides convenience when studying the CPE: different values of $\lambda$ on the likelihood term can be naturally absorbed into the Gaussian densities by adjusting the variance (dividing by $\lambda$) without hindering the exact inference step. We describe them in detail in the following.
```

## Remarks

- This condition is what distinguishes the linear-regression illustration from the neural-network experiments of the same paper, which use stochastic gradient Langevin dynamics (Appendix C.2).
- Because both the likelihood and the prior are Gaussian, tempering the likelihood can be absorbed into the Gaussian variances without preventing exact inference.
