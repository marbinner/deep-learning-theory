---
type: result
summary: "For three agnostic reward models, expected regularized return of regularized successor features equals a reference value plus a feature-dependent trace term over T(1−γ), up to an inverse-temperature-squared error."
rigor: proved
kind: theorem
provenance: published
source: "[[ollivier2025which]]"
locator: "Section 5, Theorem 8, Equations (25) and (26)"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]", "[[Agnostic downstream reward models]]"]
independent-of: [data, initialization, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Regularized return]]", "[[Regularized successor features]]", "[[Advantage kernel]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with reference policy $g_0$, stationary state-action distribution $\nu$ and temperature $T$. Let $\xi$ be a feature map and let $\Xi\in\mathbb{R}^{\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert\times m}$ be the matrix whose rows are $\xi(s,a)^\top$, with $L^2(\nu)$-orthonormal columns. Let $\hat g$ be the policy returned by [[Regularized successor features]] for a reward $r$, and let $G^g_r$ be its [[Regularized return]]. For Gaussian rewards or goal-reaching rewards from the three [[Agnostic downstream reward models]],

$$\mathbb{E}_r[G^{\hat g}_r]=\mathbb{E}_r[G^{g_0}_r]+\frac{1}{T(1-\gamma)}\operatorname{tr}\!\left(\Xi^\top\mathcal{A}_{g_0}\Xi\right)+O(1/T^2).$$

For the scattered random reward model with intensity $\kappa$, mean $\mu$ and variance $\varsigma^2$,

$$\mathbb{E}_r[G^{\hat g}_r]=\mathbb{E}_r[G^{g_0}_r]+\frac{1}{T(1-\gamma)}\left(\kappa(\mu^2+\varsigma^2)\operatorname{tr}\!\left(\Xi^\top\mathcal{A}_{g_0}\Xi\right)-(\kappa\mu)^2\xi_{\mathrm{cst}}^\top\mathcal{A}_{g_0}\xi_{\mathrm{cst}}\right)+O(1/T^2),$$

where $\xi_{\mathrm{cst}}$ is the projection of the constant reward onto the span of the features.

```quote
#### Theorem 8 (Expected regularized return depending on the features).

Let $\varphi$ be a set of basic features for successor features. Without
loss of generality, we
assume that these features are $L^{2}(\rho)$-orthonormal.

Given a reward $r$, let $\hat{Q}(s,a)\mathrel{\mathop{:}}=z^{\top}\psi(s,a)$ be the
$Q$-function (17) estimated by regularized successor features, with $z$ given
by (16). Let $\hat{\pi}=\mathrm{Bolt}_{\pi_{0}}(\hat{Q})$ be the estimated
regularized-optimal policy.

Then, for the reward models of Section 3, on
average for $r$ in the model,
the regularized return $G^{\hat{\pi}}_{r}$ of the estimated policy
satisfies:

- •

For the random Gaussian or random goal-reaching reward models,

$$\mathbb{E}_{r}[G^{\hat{\pi}}_{r}]=\mathbb{E}_{r}[G^{\pi_{0}}_{r}]+\frac{1}{T(1-\gamma)}\Tr(\varphi^{\!\top}\!\mathcal{A}_{\pi_{0}}\varphi)+O(1/T^{2}).$$

(25)

- •

For the scattered random reward model with intensity $\kappa$, mean $\mu$
and variance $\sigma^{2}$,

$$\mathbb{E}_{r}[G^{\hat{\pi}}_{r}]=\mathbb{E}_{r}[G^{\pi_{0}}_{r}]+\frac{1}{T(1-\gamma)}\left(\kappa(\mu^{2}+\sigma^{2})\Tr(\varphi^{\!\top}\!\mathcal{A}_{\pi_{0}}\varphi)-(\kappa\mu)^{2}\varphi_{\mathrm{cst}}^{\!\top}\!\,\mathcal{A}_{\pi_{0}}\varphi_{\mathrm{cst}}\right)+O(1/T^{2})$$

(26)

where $\varphi_{\mathrm{cst}}$ is the $L^{2}(\rho)$-orthogonal projection of the
constant reward $r=\mathbbm{1}$ onto the span of the features.
```

> [!notation]
> - $g_0$ — the fixed reference policy.
> - $\nu$ — the stationary state-action distribution of $g_0$.
> - $T$ — the KL temperature.
> - $\xi$ — the feature map from state-action pairs to $\mathbb{R}^m$.
> - $\Xi$ — the design matrix whose rows are $\xi(s,a)^\top$.
> - $\mathcal{A}_{g_0}$ — the advantage kernel of $g_0$.
> - $\hat g$ — the regularized successor-features policy.
> - $G^g_r$ — the regularized return of policy $g$ on reward $r$.
> - $\xi_{\mathrm{cst}}$ — the projection of the constant reward onto the feature span.
> - $\kappa$ — the intensity of the scattered reward model.
> - $\mu$ — the mean of the scattered reward weights.
> - $\varsigma^2$ — the variance of the scattered reward weights.

## Proof

The source expands the regularized return in powers of $1/T$ around the reference policy $g_0$, expresses the leading gain through the advantage function of $r$ under $g_0$, and evaluates the average quadratic form of the reward under each reward model using the advantage kernel; the trace of $\Xi^\top\mathcal{A}_{g_0}\Xi$ is the feature-dependent leading term.

## Remarks

- The source writes the features as `\varphi`, the reference policy as `\pi_0`, the stationary distribution as `\rho` and the eigenvalues as `\lambda_i`; this note writes $\xi$, $g_0$, $\nu$ and $\kappa_i$. The dimension $m$ replaces the source's `d`.
- The $O(1/T^2)$ error allows variants of the KL penalty (reversed KL, or evaluation at states visited by $g_0$) to share the same leading conclusion for large $T$.
