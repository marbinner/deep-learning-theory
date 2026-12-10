---
type: result
aliases: [The risk of ridge regression falls monotonically with model size in the latent space model]
summary: In the latent space model of Hastie et al., the risk of ridge regression with its optimal penalty falls monotonically as the number of observed features grows.
rigor: empirical
provenance: published
source: "[[hastie2022surprises]]"
locator: "Section 6.2, items 1 to 3"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear model with additive noise]]", "[[Ridge estimator]]", "[[Linear regression (definition)]]"]
unreported: [initialization]
quantity: ["[[Out-of-sample prediction risk]]"]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Assume the latent space model of [[hastie2022surprises]], Section 5.4: the labels are linear in a latent vector that the learner does not observe, and the observed inputs are a noisy linear function of that latent vector. Fit by [[Ridge estimator|ridge regression]] with a fixed penalty, and let the risk be the [[out-of-sample prediction risk]] against the conditional mean of the label. Under [[proportional asymptotics]], with $n,p\to\infty$ and $p/n\to\gamma$, and with the latent dimension in proportion to the observed features, $d/p\to\psi$, the plotted risk curves show that

- minimized at large $\gamma \gg 1$, for every penalty in the range studied;
- monotone decreasing in $\gamma$ for a penalty large enough; the divergence of the risk at the interpolation threshold $\gamma = 1$ is smoothed out by regularization;
- minimized at $\lambda \to 0$, that is by the [[Minimum-norm least squares estimator]], at large $\gamma$; the paper notes that the optimal penalty still vanishes when the observed features are noisy, $\sigma_\xi>0$ (its Figure 10, which plots the risk against $\lambda$).

The optimally tuned penalty gives a risk that is monotone decreasing in $\gamma$.

> [!notation]
> - $\psi$ — the limiting ratio of the latent dimension to the number of observed features.
> - $\xi$ — the feature noise of the latent-space construction; $\sigma_\xi$ is its standard deviation.

```quote
- 1.

Independently of $\lambda$ in the probed range, the risk is minimized at large overparametrization $\gamma\gg 1$.

- 2.

As expected, the divergence of the risk at the interpolation threshold $\gamma=1$ is smoothed out by regularization, and the risk becomes a monotone decreasing function of $\gamma$ when $\lambda$ is large enough. Crucially, the optimal amount of regularization (corresponding to the lower envelope of these curves) results in a monotonically decreasing risk.

- 3.

At large overparametrization, the optimal value of the regularization parameter is $\lambda\to 0$.
```

## Proof

In [[hastie2022surprises]], Section 6.2: Eqs. (38) and (39) of their Theorem 5 are specialized to the latent space model of Section 5.4, whose limiting bias and variance are Eqs. (30)–(32) of their Corollary 4. The authors plot the resulting curves and state the three points above from them, without a separate proof.

## Remarks

- The source's own summary of the model appears in its introduction, where it says that for natural choices of the model parameters the risk is monotone decreasing in the overparametrized regime and reaches its global minimum as the model size grows, “a qualitative behavior [that] matches the one observed for neural networks”.
- The mechanism the source gives for the optimality of vanishing penalty is that the noise in the features acts as an extra ridge term: the observed inputs are a noisy version of their noiseless latent linear image, so their kernel is approximately the noiseless kernel plus a multiple of the identity, which regularizes the problem on its own.
- The model is a case of a linear model with a correlated covariance in which the coefficient vector is aligned with the top eigenvectors of the covariance, which the source regards as a misspecified model and treats in its Section 5.4; see the remarks of [[Risk of minimum-norm least squares in a misspecified isotropic model]].
- The latent space model is connected to non-linear random features models: its Eq. (24) is a random features model with the uncorrelated remainder replaced by independent Gaussian noise.