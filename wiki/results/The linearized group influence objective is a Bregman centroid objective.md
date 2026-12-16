---
type: result
summary: The linearized group PBRF objective equals a Bregman centroid objective, whose centroid is the additive group influence estimate formed from the member-wise response points.
rigor: proved
kind: theorem
provenance: published
source: "[[choi2026groups]]"
locator: "Section 3.1, Theorem 3.1"
uses: ["[[Effect of removing a group of training examples]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Influence functions and data attribution]]"]
review: draft
---

Let $J$ be a nonempty group of $|J|$ training examples, let $\hat\theta$ be the fixed parameters of the original model, let $G$ be a positive-definite matrix, and let $g_i$ be the gradient of the loss on example $i$ at $\hat\theta$. For a reweighting strength $\varepsilon$, define the linearized group objective

$$Q_J^{\mathrm{lin}}(\theta;\varepsilon)=\frac12(\theta-\hat\theta)^\top G(\theta-\hat\theta)+\varepsilon\,c_J^\top(\theta-\hat\theta),\qquad c_J=\sum_{i\in J}g_i,$$

and the member-wise response points

$$\tilde\theta_i(\varepsilon)=\hat\theta-\varepsilon\,|J|\,G^{-1}g_i,\qquad i\in J.$$

Write $D_G(u,v)=\frac12(u-v)^\top G(u-v)$ for the Bregman divergence of the quadratic potential. Then for every $\theta\in\mathbb R^p$,

$$Q_J^{\mathrm{lin}}(\theta;\varepsilon)=\frac{1}{|J|}\sum_{i\in J}D_G\bigl(\tilde\theta_i(\varepsilon),\theta\bigr)+K,$$

where $K$ depends only on $J$ and $\varepsilon$, not on $\theta$. The unique minimizer of $Q_J^{\mathrm{lin}}$ is the centroid

$$\hat\theta_J(\varepsilon)=\frac{1}{|J|}\sum_{i\in J}\tilde\theta_i(\varepsilon)=\hat\theta-\varepsilon\,G^{-1}c_J,$$

which is the additive group influence parameter estimate.

```quote
#### Theorem 3.1 (Bregman centroid representation of the linearized group PBRF) .

Let $G\succ 0$, let $\Phi_{G}$ and $Q^{\mathrm{lin}}_{\mathcal{S}}$ be as in Equation 5, and let $\mathcal{S}\subseteq[N]$ have size $m$ with response points defined by Equation 7.
For every $\theta\in\mathbb{R}^{d}$,

$\displaystyle Q^{\mathrm{lin}}_{\mathcal{S}}(\theta;\epsilon)=\frac{1}{m}\sum_{i\in\mathcal{S}}D_{\Phi_{G}}\bigl(\widetilde{\theta}_{i}^{(m)}(\epsilon),\theta\bigr)+K_{\mathcal{S}}(\epsilon),$

(8)

where $K_{\mathcal{S}}(\epsilon)\coloneq-\frac{\epsilon^{2}m}{2}\sum_{i\in\mathcal{S}}z_{i}^{\top}G^{-1}z_{i}$ is independent of $\theta$.
The unique minimizer is

$$\widehat{\theta}_{\mathcal{S}}(\epsilon)\;=\;\frac{1}{m}\sum_{i\in\mathcal{S}}\widetilde{\theta}_{i}^{(m)}(\epsilon)\;=\;\theta_{0}-\epsilon G^{-1}c_{\mathcal{S}}.$$
```

> [!notation]
> - $G$ — a positive-definite curvature matrix, the damped generalized Gauss-Newton matrix in the source.
> - $g_i$ — the gradient of the loss on training example $i$ at the original model parameters.
> - $\varepsilon$ — the strength with which the group's training losses are reweighted.
> - $c_J$ — the sum of the gradients of the group's examples.
> - $Q_J^{\mathrm{lin}}(\theta;\varepsilon)$ — the linearized group PBRF objective.
> - $u$ — a first parameter vector argument of the Bregman divergence.
> - $v$ — a second parameter vector argument of the Bregman divergence.
> - $D_G(u,v)$ — the Bregman divergence of the quadratic potential $\frac12\theta^\top G\theta$.

## Proof

The source proves the identity in Appendix B.3 by completing the square in each summand and applying the Bregman centroid lemma (Lemma B.1 of the source). The identity holds for every $\theta$ and every real reweighting strength $\varepsilon$, including zero.

## Remarks

- The source writes the group as `\mathcal{S}`, its size as `m` and the original parameters as `\theta_0`; this note writes $J$, $|J|$ and $\hat\theta$, because $m$ is width and $\theta_0$ is the initialization in this wiki. The source's `z_i` is the gradient $g_i$ here, and its `\epsilon` is $\varepsilon$ here.
- The theorem is an identity for the linearized objective $Q_J^{\mathrm{lin}}$, not for the nonlinear proximal Bregman response function or for retraining; the paper says the centroid characterization is exact for the linearized response (Sections 3.1 and 6).
- Because the identity holds for any positive-definite $G$ and any gradients, it names no model system or architecture.
