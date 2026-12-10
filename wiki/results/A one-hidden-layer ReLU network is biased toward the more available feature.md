---
type: result
summary: "In a one-hidden-layer ReLU network in the kernel limit, the sensitivity difference of the kernel regression predictor to the two features is first non-zero at the ninth derivative, with the sign that favours the more available feature."
rigor: proved
kind: theorem
provenance: published
source: "[[herrmann2024foundations]]"
locator: "Theorem 4"
assumes: ["[[A wide ReLU network in the kernel regime with a small feature covariance]]", "[[Two Gaussian mixture features with independent amplification]]"]
models: ["[[Two-layer network]]"]
independent-of: [target, initialization, objective, algorithm]
shows: ["[[Shortcut learning]]"]
uses: ["[[Neural tangent kernel regression predictor (definition)]]", "[[Availability of a feature (definition)]]"]
review: draft
---

In a one-hidden-layer ReLU network in the kernel limit, the difference $|\zeta_1| - |\zeta_2|$ of the sensitivities of the [[Neural tangent kernel regression predictor (definition)]] to the availability of the two features is zero for every derivative order $1 \le \ell \le 8$. The first non-zero difference is at $\ell = 9$, and is

$$|\zeta_1| - |\zeta_2| = \frac{5670}{\lVert \boldsymbol{A}\mu \rVert^{18}} (a_1 a_2 \mu_1 \mu_2)^{8} (a_1^2 \mu_1^2 - a_2^2 \mu_2^2),$$

so that $\operatorname{sign}\big((|\zeta_1| - |\zeta_2|)(a_1 - a_2)\big) = \operatorname{sign}\big((a_1^2\mu_1^2 - a_2^2\mu_2^2)(a_1 - a_2)\big)$: whenever the two features are equally predictive, $\mu_1 = \mu_2$, the sign is $+1$ for every pair of amplifications, and the network is biased toward the more available feature. This is the theoretical account the source gives for the [[Shortcut bias (definition)]] of its nonlinear models: nonlinearity, not depth alone, is what brings the bias.

```quote
In a ReLU network, $|\zeta_{1}|-|\zeta_{2}|=0$ for any $1\leq m\leq 8$. The first non-zero $|\zeta_{1}|-|\zeta_{2}|$ happens at $m=9$ and has the following form, [...] Recall from Section 3 that feature predictivity $\rho_{i}$ is related to $\mu_{i}$ via $\rho_{i}=\frac{1}{2}(1+\mathrm{erf}(\frac{\mu_{i}}{\sqrt{2}}))$. [...] Thus, for equally predictive features, the ReLU networks are always biased toward the more available feature.
```

> [!notation]
> - $\zeta_i$ — the sensitivity of the alignment between the network's predictor and the target to the availability of feature $i$: the $\ell$-th derivative of the alignment with respect to an extra diagonal scaling $\varsigma_i$ of the feature's embedding, evaluated at $\varsigma_1 = \varsigma_2 = 1$; the scaling matrix $\operatorname{diag}(\varsigma_1, \varsigma_2)$ is applied on top of $\boldsymbol{A}$, so at $\varsigma_1 = \varsigma_2 = 1$ the amplifications $a_1, a_2$ are free parameters of the result, not the point of evaluation. The sensitivity reads the amplification as the interpretable meaning of the scaling.
> - $a_i$ — the amplification of feature $i$ in the two-dimensional latent space; the same as $\alpha_i$ of the generative framework.
> - $\varsigma_i$ — the extra diagonal scaling of the embedding of feature $i$ that the sensitivity differentiates; $\varsigma_1 = \varsigma_2 = 1$ is the unmodified embedding. The wiki reserves $b$ for a bias vector and $s$ is the covariance scale of [[A wide ReLU network in the kernel regime with a small feature covariance]], so this note reads the source's scaling symbol as $\varsigma_i$; the source writes the alignment as a function of that scaling, in its own symbol.
> - $\mu_i$ — the mean of the feature $z_i$ in a class, a positive number; the predictivity $\rho_i$ is an increasing function of $\mu_i$.
> - $\boldsymbol{A}$ — the diagonal matrix of the two-dimensional latent space whose diagonal entries are the amplifications $a_1, a_2$.
> - $\mathrm{ord}$ — the order of the derivative, written $\ell$ in the prose of this note: the source writes $m$, which the wiki reserves for a width, and $\ell$ for the loss on one example.

## Proof

In the source, Appendix H.2 (Theorem 6): expand the kernel regression predictor in the eigenfunctions of the approximated ReLU kernel, which has two non-zero eigenvalues (Theorem 2), and compute the ninth derivatives of the alignment under the small-covariance approximation.

## Remarks

- The bias is toward the more available feature *and* toward the more predictive one: the sign is $+1$ only when the more available feature is also at least as predictive as the other, $a_1^2\mu_1^2 \ge a_2^2\mu_2^2$ with $a_1 \ge a_2$. The source's Figure 5 plots the regions of the $(a_1, a_2)$ plane where the sign is $+1$ or $-1$; outside them the bias is toward the less available feature, which is the case where the shortcut feature is much less predictive than the core one.
- The theorem is about the kernel regression predictor of the wide-network limit with the quadratic approximation of the ReLU kernel and a small feature covariance, not about a trained finite network; the source checks in its Appendix I that the exact kernel and a real covariance give the same trend.
- The statement is the counterpart of [[A linear network is unbiased to feature availability]]: the same sensitivity is identically zero for a linear network, so the ninth-derivative bias is what the nonlinearity of the ReLU adds.