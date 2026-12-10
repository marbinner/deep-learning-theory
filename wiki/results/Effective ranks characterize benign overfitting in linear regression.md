---
type: result
summary: Under sub-Gaussian covariates, the minimum-norm interpolant predicts nearly optimally exactly when the covariance has a large effective rank in its low-variance tail.
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2020benign]]"
locator: "Theorem 4"
assumes: ["[[Sub-Gaussian linear regression]]", "[[More parameters than samples]]", "[[Linear regression (definition)]]", "[[No explicit regularization]]", "[[Minimum-norm least squares estimator]]"]
independent-of: [initialization]
uses: ["[[Effective rank of a covariance]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
explains: ["[[Benign overfitting]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[Sub-Gaussian linear regression]] with covariance $\Sigma$ and effective ranks $r_k$ and $s_k$. For any sub-Gaussian parameter $\varsigma_x$ there are constants $q, q_1, c > 1$, depending only on $\varsigma_x$, for which the following holds. Define

$$k^\star = \min\{k \ge 0 : r_k(\Sigma) \ge q n\},$$

with the minimum of the empty set taken as $\infty$. Suppose that $\delta < 1$ and $\log(1/\delta) < n/c$. Let $\hat\theta$ be the [[minimum-norm least squares estimator]] and let $R(\hat\theta)$ be its [[out-of-sample prediction risk]]. If $k^\star \ge n/q_1$, then $\mathbb{E} R(\hat\theta) \ge \sigma^2/c$. Otherwise, with probability at least $1-\delta$,

$$R(\hat\theta) \le c\left(\lVert\theta^\star\rVert^2 \lVert\Sigma\rVert \max\left\{\sqrt{\frac{r_0(\Sigma)}{n}}, \frac{r_0(\Sigma)}{n}, \sqrt{\frac{\log(1/\delta)}{n}}\right\} + \log(1/\delta)\,\sigma_y^2 \left(\frac{k^\star}{n} + \frac{n}{s_{k^\star}(\Sigma)}\right)\right),$$

and

$$\mathbb{E} R(\hat\theta) \ge \frac{\sigma^2}{c}\left(\frac{k^\star}{n} + \frac{n}{s_{k^\star}(\Sigma)}\right).$$

Moreover, there are universal constants $a_1, a_2, n_0$ such that for every $n \ge n_0$, every $\Sigma$ and every $\varrho \ge 0$ there is a $\theta^\star$ with $\lVert\theta^\star\rVert = \varrho$ such that, for $x \sim \mathcal{N}(0, \Sigma)$ and $y \mid x \sim \mathcal{N}(x^\top \theta^\star, \lVert\theta^\star\rVert^2 \lVert\Sigma\rVert)$, with probability at least $1/4$,

$$R(\hat\theta) \ge \frac{1}{a_1}\lVert\theta^\star\rVert^2 \lVert\Sigma\rVert\, \mathbf{1}\left[\frac{r_0(\Sigma)}{n\log(1+r_0(\Sigma))} \ge a_2\right].$$

> [!notation]
> - $k^\star$ — the smallest $k$ for which the effective rank of the tail reaches $q n$.
> - $\delta$ — the failure probability of the upper bound.
> - $q$ — a constant greater than one, the threshold for the effective rank of the tail.
> - $q_1$ — a constant greater than one, the threshold above which the tail is not benign.
> - $c$ — a constant greater than one in the risk bounds.
> - $a_1$, $a_2$, $n_0$ — universal constants in the Gaussian lower bound.
> - $\varrho$ — the norm of the coefficient vector in that lower bound.

```quote
Theorem 4. For any $\sigma_{x}$ there are $b,c,c_{1}>1$ for which the following holds. Consider a linear regression problem from Definition 1. Define

$$k^{*}=\min\left\{k\geq 0:r_{k}(\Sigma)\geq bn\right\},$$

where the minimum of the empty set is defined as $\infty$. Suppose $\delta<1$ with $\log(1/\delta)<n/c$. If $k^{*}\geq n/c_{1}$, then $\mathbb{E}R(\hat{\theta})\geq\sigma^{2}/c$. Otherwise,

$\displaystyle R(\hat{\theta})$ $\displaystyle\leq c\left(\|\theta^{\ast}\|^{2}\left\|\Sigma\right\|\max\left\{\sqrt{\frac{r_{0}(\Sigma)}{n}},\frac{r_{0}(\Sigma)}{n},\sqrt{\frac{\log(1/\delta)}{n}}\right\}\right){}+c\log(1/\delta)\sigma^{2}_{y}\left(\frac{k^{*}}{n}+\frac{n}{R_{k^{*}}(\Sigma)}\right)$

with probability at least $1-\delta$, and

$$\mathbb{E}R(\hat{\theta})\geq\frac{\sigma^{2}}{c}\left(\frac{k^{*}}{n}+\frac{n}{R_{k^{*}}(\Sigma)}\right).$$

Moreover, there are universal constants $a_{1},a_{2},n_{0}$ such that for all $n\geq n_{0}$, for all $\Sigma$, for all $t\geq 0$, there is a $\theta^{*}$ with $\|\theta^{*}\|=t$ such that for $x\sim{\cal N}(0,\Sigma)$ and $y|x\sim{\cal N}(x^{\top}\theta^{*},\|\theta^{*}\|^{2}\|\Sigma\|)$, with probability at least $1/4$,

$\displaystyle R(\hat{\theta})\geq\frac{1}{a_{1}}\|\theta^{\ast}\|^{2}\left\|\Sigma\right\|\mathbbm{1}\left[\frac{r_{0}(\Sigma)}{n\log\left(1+r_{0}(\Sigma)\right)}\geq a_{2}\right].$
```

## Proof

In [[bartlett2020benign]], Section 5. The upper bound combines Lemmas 11 and 17 with the bound on the bias in Appendix J; the lower bound uses Lemma 16 and Appendix K. The last paragraph is proved in Appendix K.

## Remarks

- The source calls a sequence of covariances $\Sigma_n$ *benign* when $r_0(\Sigma_n)/n \to 0$, $k_n^\star/n \to 0$ and $n/s_{k_n^\star}(\Sigma_n) \to 0$ (Section 3.1).
- The theorem is non-asymptotic: $n$, $p$ and the covariance are fixed, and the bounds hold with the stated probability.
- The predictor is linear and is fitted by least squares with [[no explicit regularization]], as in [[Linear regression (definition)|linear regression]] with the Hilbert space $\mathbb{H}$ in place of $\mathbb{R}^p$. That there are [[more parameters than samples]] follows from the last assumption of the source's Definition 1. The estimator is given in closed form, so nothing is initialized.
- The source writes `R_k` for $s_k$ and `\lambda_i` for $\nu_i$. In its Definition 1 the noise is $\sigma_y^2$-subgaussian conditionally on the input, and the wiki's [[Sub-Gaussian linear regression]] calls that parameter $\upsilon$: the two names are one quantity, and Theorem 4 bounds the risk with the source's. The wiki's notation reserves $\sigma$ for a standard deviation, and its subscript names the quantity, so $\sigma_y$ reads as the scale of the label noise $y$; the source's $\sigma_y$ is the sub-Gaussian parameter of the conditional noise, a tail parameter and not a variance, which is why the wiki's own notes write it $\upsilon$. It states the result for a separable Hilbert space; the finite-dimensional case is included.
- The conditional mean of the label must be linear in the input. The source lists the misspecified case as an open problem.
