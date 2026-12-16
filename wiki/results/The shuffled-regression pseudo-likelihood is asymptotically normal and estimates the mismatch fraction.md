---
type: result
kind: theorem
summary: The pseudo-likelihood estimator of a partially shuffled linear regression is asymptotically normal at the standard rate and jointly estimates the regression coefficients, the noise level and the fraction of mismatches.
rigor: proved
provenance: published
source: "[[slawski2019pseudo]]"
locator: "Theorem 1, Section 2"
assumes: ["[[The mismatch fraction is constant across pairs]]"]
independent-of: [architecture, initialization, algorithm]
about: ["[[Learning from noisy pairs]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider a linear regression in which a fraction $\alpha_\star$ of the predictor–response pairs are mismatched — the response of a pair comes from a different unit than its predictor. Under (A1), (A2) and (A3) of [[slawski2019pseudo]]: the permutation is chosen uniformly among those moving exactly $\mu$ indices (A1); conditional on it the pairs are i.i.d. and zero-mean, with the joint density factoring as $f_{y\mid x}(y)\,f_x(x)$ and $f_{y\mid x} \sim \mathcal{N}(x^\top\beta^\star, \sigma_\star^2)$ (A2); and the per-pair negative log pseudo-likelihood satisfies the regularity conditions of Theorem 5.23 or Theorem 5.41 of the source's reference [42] (A3). Under (A1) and (A2) the conditional distribution of a mismatched response is the marginal of $y$, so $y_i \mid x_i$ follows the two-component mixture $(1-\alpha_\star)\,\mathcal{N}(x_i^\top\beta^\star, \sigma_\star^2) + \alpha_\star\,f_y$ with $f_y$ the marginal density of $y$ (Equation 4). The source then specializes to the isotropic Gaussian design $f_x \sim \mathcal{N}(0, I_d)$, under which $f_y \sim \mathcal{N}(0, \lVert\beta^\star\rVert^2 + \sigma_\star^2)$ and the mixture takes the explicit two-Gaussian form $(1-\alpha_\star)\,\mathcal{N}(x_i^\top\beta^\star, \sigma_\star^2) + \alpha_\star\,\mathcal{N}(0, \lVert\beta^\star\rVert^2 + \sigma_\star^2)$ (Equation 5); this isotropic design is an extra assumption, not part of (A1)–(A3). The pseudo-likelihood estimator $\hat\theta_n = (\hat\beta, \hat\sigma^2, \hat\alpha)$, the global minimizer of the negative pseudo log-likelihood, of $\theta^\star = (\beta^\star, \sigma_\star^2, \alpha_\star)$ satisfies

$$n^{1/2}(\hat\theta_n - \theta^\star) \;\to\; \mathcal{N}(0, H_\star^{-1} G^\star H_\star^{-1})$$

in distribution as $n \to \infty$, with $H_\star$ the expected Hessian and $G^\star$ the outer product of the score at $\theta^\star$, both consistently estimated by the empirical counterparts (Theorem 1).

> [!notation]
> - $\alpha_\star$ — the fraction of mismatched pairs: the probability that the response of a pair comes from a different unit than its predictor.
> - $\mu$ — the number of mismatched pairs: the count of indices the permutation moves. The source writes it `k`.
> - $\beta^\star$ — the true regression coefficients.
> - $\sigma_\star$ — the noise level: the standard deviation of the additive error.
> - $H_\star$ — the expected negative Hessian of the log pseudo-likelihood at $\theta^\star$.
> - $G^\star$ — the expected outer product of the score of the log pseudo-likelihood at $\theta^\star$.
> - $\hat\theta_n$ — the pseudo-likelihood estimator of $\theta^\star = (\beta^\star, \sigma_\star^2, \alpha_\star)$.
> - $\hat\beta$ — the estimator of the regression coefficients.
> - $\hat\alpha$ — the estimator of the fraction of mismatched pairs.
> - $\hat\sigma$ — the estimator of the noise level.

```quote
Theorem 1. Under (A1), (A2), and (A3), [...] in distribution as $n\rightarrow\infty$, where $H_{*}=\mathbf{E}\left[-\nabla_{\theta}^{2}\log f(y|\mathbf{x};\theta^{*})\right]$ and $G^{*}=\E\left[\nabla_{\theta}\log f(y|\mathbf{x};\theta^{*})\,\nabla_{\theta}\log f(y|\mathbf{x};\theta^{*})^{\top}\right]$.
```

## Proof

The source proves Theorem 1 by invoking the standard theory of pseudo-likelihood estimation under the regularity conditions (A3) — those of Theorem 5.23 or Theorem 5.41 of its reference [42] — and omits the details (Section 2).

## Remarks

- The mismatch component of the mixture is the marginal distribution of the response: a mismatched pair shares the distribution of $y$ but carries no information tying the two records together beyond that. The wiki's reading is that this is the closest existing model to "the mismatched pair shares a coarse category" in a setting where the fraction can be estimated.
- The source reports that while in theory an arbitrary constant fraction of mismatches can be tolerated, in practice $\alpha_\star \approx 0.7$ typically constitutes the limit (Section 1); in its simulations the coefficient error stays within a factor of $1.3$ of the oracle at $\alpha_\star = 0.1$ and grows to a factor of $3$ and higher at $0.6$ (Section 4, Table 1), and the estimation of $\alpha_\star$ and $\sigma_\star$ becomes a serious challenge at $\alpha_\star \in \{0.6, 0.7\}$ (Section 4).
- The permutation itself is not estimated by a new method; the plug-in approach of [34] of the source can be applied (Section 2, Remark).