---
type: result
summary: "With noiseless labels on the sphere, when the sample size and width scale as the same non-integer power of the input dimension, the test error depends on the penalty, size ratio and activation and peaks at interpolation."
rigor: proved
kind: theorem
provenance: published
source: "[[hu2024asymptotics]]"
locator: "Theorem 1 and Definition 2(1); Section 2.3"
assumes: ["[[Inputs uniform on the sphere]]", "[[First-layer weights uniform on the sphere]]", "[[Noiseless labels]]", "[[Squared loss]]", "[[Random features model (definition)]]", "[[Exact minimizer of the training objective]]", "[[Activation with nonzero Hermite coefficients up to a level and a nonzero tail]]", "[[Target with deterministic low-degree part and random high-degree coefficients]]", "[[Sample size and width scale as powers of the input dimension]]"]
contradicts: ["[[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]"]
shows: ["[[Double descent]]"]
models: ["[[Random features model]]"]
about: ["[[Limitations of the kernel regime]]", "[[Double descent]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and the labels be noiseless ([[Noiseless labels]]). Let the width $m$ and sample size $n$ scale as the same non-integer power of the input dimension as in [[Sample size and width scale as powers of the input dimension]]: $\kappa_1 = \kappa_2 = \kappa \in (k,k+1)$ for an integer $k$, with limits $c_1, c_2 > 0$, so the level is $s = \lceil\kappa\rceil = k+1$ and $\kappa < s$. Let the activation $\varphi$ of the [[Random features model (definition)|random features model]] satisfy [[Activation with nonzero Hermite coefficients up to a level and a nonzero tail]] at level $s$, and let the target satisfy [[Target with deterministic low-degree part and random high-degree coefficients]] at level $s$. Fit the model with $m$ features $\varphi(\langle x,w_j\rangle/\sqrt{d})$, whose first-layer weights $w_j$ are [[First-layer weights uniform on the sphere|uniform on the sphere]] of radius $\sqrt{d}$, by ridge regression on the output weights minimizing
$$\sum_{i=1}^{n}\bigl(y_i-f(x_i;a)\bigr)^2+\lambda\lVert a\rVert_2^2$$
at its exact minimizer ([[Exact minimizer of the training objective]]), with any fixed $\lambda > 0$ on this sum of squared errors.

Then the test error $R$ satisfies, as $d \to \infty$,

$$\mathbb{E}\left| R - \left[ F_s^2 \, \mathcal{B}_{\mathrm{test}} + F_{>s}^2 \left(1 + \mathcal{V}_{\mathrm{test}}\right) \right] \right| = o_d(1),$$

where the expectation is over the training inputs, the random features and the random target coefficients, $\bar\lambda = \lambda/\mu_{>s}^2$, $\zeta = \mu_s/\mu_{>s}$, and

$$\mathcal{B}_{\mathrm{test}} = -\frac{\tau_2'(\bar\lambda)}{\tau_1^2(\bar\lambda)}, \qquad \mathcal{V}_{\mathrm{test}} = -\frac{\tau_1'(\bar\lambda)}{\tau_1^2(\bar\lambda)} - 1,$$

with $\tau_1,\tau_2$ the two fixed points of Definition 1 of the source at level $s$. In this critical case $\kappa_1=\kappa_2<s$, the two factors $\mathcal{B}_{\mathrm{test}}$ and $\mathcal{V}_{\mathrm{test}}$ depend only on the ratio $c_1/c_2$, the activation through $\zeta$, and the rescaled penalty $\bar\lambda$.

The source states that in this critical regime the test error is non-monotonic with a peak at the interpolation threshold $n=m$, where $c_1/c_2=1$, and that the peak diverges as $\lambda \to 0$. It also states that when $\kappa_1=\kappa_2<s$, the test error tends to $\lVert\Pi_{>s-1}f^\star\rVert_{L_2}^2 = \lVert\Pi_{>k}f^\star\rVert_{L_2}^2$ as $c_2 \to 0$ or $c_2 \to \infty$ with $c_1$ fixed. Thus for comparable sample size and width at the same non-integer exponent and fixed $\lambda>0$, the test error is not the projection norm of the conjecture but carries the penalty, ratio and activation dependence above; at the interpolation ratio $n=m$ and small enough $\lambda$, the peak exceeds that norm.

> [!notation]
> - $\kappa$ — the common exponent of the width and the sample size, assumed equal here.
> - $\Pi_{>k}$ — the orthogonal projection onto the spherical harmonics of degree above $k$.
> - $\bar\lambda$ — the rescaled penalty $\lambda/\mu_{>s}^2$.
> - $\zeta$ — the ratio $\mu_s/\mu_{>s}$ of the degree-$s$ Hermite coefficient of the activation to the size of its part above degree $s$.
> - $\tau_1$, $\tau_2$ — the two fixed points at level $s$ defined in Definition 1 of the source, functions of $\bar\lambda$.
> - $\gamma$ — a positive constant, however small, in the window of the conjecture.

```quote
Critical regime $\kappa_{1}=\kappa_{2}$: let $\tau_{1},\tau_{2}$ be the fixed points defined in Definition 1. Then

$$\mathcal{B}_{{\sf test}}=-\frac{\tau_{2}^{\prime}(\bar{\lambda})}{\tau_{1}^{2}(\bar{\lambda})}\,,\qquad{\mathcal{V}}_{{\sf test}}=-\frac{\tau_{1}^{\prime}(\bar{\lambda})}{\tau_{1}^{2}(\bar{\lambda})}-1\,,\qquad\alpha_{c}=\bar{\lambda}^{2}\tau_{1}^{2}(\bar{\lambda})\,,$$
[...]
If $\kappa_{1}=\kappa_{2}<\ell$, then $\mathcal{B}_{{\sf test}}$, ${\mathcal{V}}_{{\sf test}}$, and $\alpha_{c}$ only depend on $(\theta_{1}/\theta_{2},\zeta,\bar{\lambda})$.
[...]
Figure 4 considers the critical regimes $\kappa_{1}=\kappa_{2}\in\{1.5,2\}$. In this regime, the test error exhibits a non-monotonic behavior with a peak at the interpolation threshold $n/p=\theta_{2}/\theta_{1}=1$.
[...]
Finally when $\kappa_{1}=\kappa_{2}<\ell$ (right plot), the KRR test error and approximation error are both equal to $\|{\mathsf{P}}_{>\ell-1}f_{*}\|_{L^{2}}^{2}$ and thus $R_{{\sf test}}\to\|{\mathsf{P}}_{>\ell-1}f_{*}\|_{L^{2}}^{2}$ under both limits $\theta_{2}\to 0$ and $\theta_{2}\to\infty$.
```

## Proof

In the source, Theorem 1 is proved in Section 4 using the fixed points of Definition 1 and a Stieltjes transform of a block kernel matrix with a leave-one-out analysis in spherical harmonics; Definition 2(1) gives the critical formulas. Substituting $\kappa_1=\kappa_2=\kappa<s$ into Definition 2(1) and setting the noise variance to zero gives the formula in the statement. Section 2.3 reports the peak at $n=p$ and the two limits of the test error for $\kappa_1=\kappa_2<s$.

## Remarks

- **Relation to the conjecture.** The conjecture [[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]] covers every integer $k$ and every $d^{k+\gamma} \le \min(n,m) \le d^{k+1-\gamma}$. Take $m = c_1 d^\kappa$ and $n = c_2 d^\kappa$ with $k < \kappa < k+1$ and $c_1,c_2>0$; for any $\gamma < \min(\kappa-k, k+1-\kappa)$ the sizes lie in that window for all large $d$. The conjecture then predicts $R = \lVert\Pi_{>k}f^\star\rVert_{L_2}^2 + \lVert f^\star\rVert_{L_2}^2 o_{d,\mathbb{P}}(1)$. The theorem above instead gives $F_s^2 \mathcal{B}_{\mathrm{test}} + F_{>s}^2(1+\mathcal{V}_{\mathrm{test}})$ with $s=k+1$, which depends on $\lambda$, $c_1/c_2$, $\zeta$ and the target and has the interpolation peak; so it contradicts the conjecture's formula in this case.
- **What the counterexample assumes.** The contradiction is for typical target functions under [[Target with deterministic low-degree part and random high-degree coefficients]], not for a single deterministic target sequence: the source states convergence in $L^2$ over the target draw and leaves the pointwise statement open (Section 2.2). It uses noiseless labels, which satisfy the source's noise condition with zero noise variance, and a fixed source penalty $\lambda>0$ on the sum of squared errors, equivalently averaged-loss penalty $\lambda/n$; the peak is shown to diverge as $\lambda\to 0$ afterwards, and whether the limits commute is left open. The event is inside the conjecture's band because $k < \kappa < k+1$ is bounded away from both integers by $\gamma$.
- **Notation and normalization.** The source writes the number of features as `p`, the level as `\ell`, the limiting ratios as `\theta_1,\theta_2`, and the activation as $\sigma$; this note writes $m,s,c_1,c_2,\varphi$ ([[Notation for data and models]], [[Notation for losses and risks]]). The source uses unit first-layer weights and features $\sigma(\langle x,w_j\rangle)$ on inputs of radius $\sqrt{d}$ (Section 1 and Appendix A), and penalizes the sum of squared errors by $\lambda\lVert a\rVert_2^2$ (Eqs. (2)-(3)). Rescaling the weights by $\sqrt{d}$ gives the radius-$\sqrt{d}$ weights and features $\varphi(\langle x,w_j\rangle/\sqrt{d})$ used here. The source's objective is $n$ times the averaged squared error plus $\lambda\lVert a\rVert_2^2$, so its penalty on the averaged loss is $\lambda/n$; a fixed source penalty corresponds to an averaged-loss penalty $\lambda/n$, not to a fixed averaged-loss penalty $\lambda>0$ (a fixed averaged-loss penalty would correspond to the source penalty $n\lambda$, which grows with $n$ and is not covered by Theorem 1). The statement above uses the source's fixed $\lambda>0$ on the sum of squared errors.
- **What it leaves out.** The integer-exponent case $\kappa_1=\kappa_2=s$ is also critical in the source's Definition 2, but it lies outside the conjecture's window $d^{k+\gamma}\le\min(n,m)\le d^{k+1-\gamma}$ and is not needed for the contradiction. The result is for random feature ridge regression with fixed first-layer weights and does not claim that training the features removes the peak.
