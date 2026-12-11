---
type: result
summary: "A single multivariate Gaussian fitted recursively on its own generated data with the unbiased sample mean and covariance collapses: its expected covariance is bounded by a geometric sequence tending to zero."
rigor: proved
kind: proposition
provenance: published
source: "[[bertrand2024stability]]"
locator: "Proposition 1"
assumes: ["[[Fully synthetic training data]]"]
independent-of: [initialization, objective, regime]
shows: ["[[Model collapse (definition)]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Let a single multivariate Gaussian $\mathcal{N}(\mu_t, \Sigma_t)$ be fitted at every step by the unbiased sample mean and the unbiased sample covariance of $n$ samples drawn from the previous step's fitted Gaussian. Then for every initialization of the mean and the covariance there is an $\alpha < 1$ with

$$\mathbb{E}\bigl(\sqrt{\Sigma_t}\bigr) \preceq \alpha^t \sqrt{\Sigma_0} \to 0 \quad \text{as } t \to \infty ,$$

in the sense of positive semidefinite matrices: the fitted covariance vanishes geometricly fast, and the model collapses to a point mass. The rate $\alpha_n$ goes to $1$ as the number of samples $n$ goes to infinity: the larger the sample, the slower the collapse.

> [!notation]
> - $\mu_t$ — the mean of the Gaussian fitted at step $t$.

```quote
Proposition 1 .

(Gaussian Collapse) For all initializations of the mean $\mu_{0}$ and the covariance $\Sigma_{0}$, iteratively learning a single multivariate Gaussian solely on its generated data yields model collapse.
More precisely, if $\mu_{t}$ and $\Sigma_{t}$ follows Equations 4 and 5, then, there exists $\alpha<1$,

$$\mathbb{E}(\sqrt{\mathbf{\Sigma}_{t}})\preceq\alpha^{t}\sqrt{\mathbf{\Sigma}_{0}}\underset{t\rightarrow+\infty}{\longrightarrow}0\kern 5.0pt.$$
```

## Proof

The source proves it in its Appendix A, by the martingale property of the unbiased estimators: the fitted covariance is a bounded supermartingale, so it converges, and the recursion on the samples forces the limit to be zero.

## Remarks

- The source presents this as a warm-up to its stability analysis: the same recursive process is stable when a sufficient fraction of real data is mixed in at every generation (its Theorem 1).
- The result is the multivariate, with-rate version of the Gaussian collapse of [[shamailov2023curse]] and [[alemohammad2024self]]; the source says it generalizes both, which proved convergence to zero of the standard deviation of a one-dimensional Gaussian and of the covariance of a single multivariate Gaussian without rates.
- The model is a single Gaussian fitted exactly; it says nothing about a neural generative model, and the rate $\alpha$ is a quantity of the analysis, not of a trained network.
