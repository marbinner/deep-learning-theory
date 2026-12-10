---
type: definition
kind: property
summary: An order on covariate shifts, under which one shift is easier than another when the ratio of its overlap coefficients to the other's is nondecreasing across the training eigendirections and its average coefficient is no larger.
source: "[[tripuraneni2021covariate]]"
locator: "Assumptions 1 and 2, and Def. 4.1"
review: draft
---

Fix the training distribution with covariance $\Sigma$, whose eigenvalues are $\kappa_1 \le \dots \le \kappa_d$ with eigenvectors $v_1, \dots, v_d$. For a test covariance $\Sigma_{\mathrm{test}}$, the **overlap coefficient** in direction $i$ is $r_i = v_i^\top \Sigma_{\mathrm{test}} v_i$: the variance that the test distribution gives to the $i$-th eigendirection of the training distribution. As $d \to \infty$, the empirical distribution of the pairs $(\kappa_i, r_i)$ is taken to converge to a distribution $\mu$ on the positive quadrant.

The distribution $\mu$ is taken to be either absolutely continuous or a finite sum of point masses, with finite expectations of $\kappa$ and of $r$.

Consider two test covariances for the same training covariance, and let $\mu_1$ and $\mu_2$ be the two limiting joint distributions, with the same marginal over $\kappa$. The shift given by $\Sigma_1$ is **easier** than the one given by $\Sigma_2$, written $\Sigma_1 \le \Sigma_2$, when the ratio $\mathbb{E}_{\mu_1}[r \mid \kappa] / \mathbb{E}_{\mu_2}[r \mid \kappa]$ is nondecreasing in $\kappa$ on the support of the training spectrum, and $\mathbb{E}_{\mu_1}[r] \le \mathbb{E}_{\mu_2}[r]$; the shift given by $\Sigma_2$ is then **harder** than the one given by $\Sigma_1$. Comparing with the test distribution that equals the training distribution, $\mu_\emptyset$, a shift is **easy** when $\Sigma \le \Sigma_\emptyset$ and **hard** when $\Sigma \ge \Sigma_\emptyset$.

```quote
Let $\mu_{1}$ and $\mu_{2}$ be LJSDs with the same marginal distribution over $\lambda$. If the asymptotic overlap coefficients are such that $\mathbb{E}_{\mu_{1}}[r|\lambda]/\mathbb{E}_{\mu_{2}}[r|\lambda]$ is nondecreasing as a function of $\lambda$ on the support of $\mu_{\text{train}}$ and ${\mathbb{E}_{\mu_{1}}[r]\leq\mathbb{E}_{\mu_{2}}[r]}$, we say $\mu_{1}$ is easier than $\mu_{2}$ (or $\mu_{2}$ is harder than $\mu_{1}$), and write $\mu_{1}\leq\mu_{2}$. Comparing against the case of no shift, $\mu_{\emptyset}$, we say $\mu_{1}$ is easy when $\mu_{1}\leq\mu_{\emptyset}$ and hard when $\mu_{1}\geq\mu_{\emptyset}$.
```

> [!notation]
> - $\kappa_i$ — the $i$-th eigenvalue of the training covariance, in nondecreasing order.
> - $v_i$ — an eigenvector of the training covariance for $\kappa_i$.
> - $r_i$ — the overlap coefficient of the test covariance in direction $i$, $r_i = v_i^\top \Sigma_{\mathrm{test}} v_i$.
> - $\mu$ — the limiting joint distribution of $(\kappa_i, r_i)$ as the input dimension grows.
> - $\mu_1$, $\mu_2$ — the joint distributions of two test covariances for the same training covariance.
> - $\mu_\emptyset$ — the joint distribution when the test covariance equals the training covariance.

## Remarks

- The order is a sufficient condition, and Section 7.1.1 of the source argues that its monotonicity is necessary to guarantee the ordering of errors in Proposition 5.7; shifts whose overlap ratios are nonmonotone can be ordered one way by one model and the other way by another, as Figure 4 shows.
- The second condition, that the average overlap coefficient of the easier shift is no larger, lets the two shifts differ in overall scale as well as in shape.
- The source writes the eigenvalue as `λ`, the overlap coefficient as `r`, and the limiting distribution as `μ`, and calls it the limiting joint spectral distribution. The symbol $\lambda$ is not used here because the wiki uses it for a ridge penalty.
- A shift with $r_i = \kappa_i$ in every direction is the no-shift case $\mu_\emptyset$; a pure scale shift has $r_i$ proportional to $\kappa_i$ in every direction.