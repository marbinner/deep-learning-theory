---
type: assumption
summary: Group influence is estimated with a damped generalized Gauss-Newton matrix, and the reference change is the nonlinear proximal Bregman response function rather than retraining.
axis: [objective, algorithm]
source: "[[choi2026groups]]"
locator: "Sections 2.1 and 2.2, equations (2)–(4)"
review: draft
---

The group influence estimate is the additive first-order estimate in which the inverse Hessian is replaced by a damped generalized Gauss-Newton matrix with positive ridge strength, for a per-example loss that is twice differentiable and convex in the model output, so that the same positive-definite curvature matrix acts on every example's gradient. The reference change for a removed group is the parameter response of the proximal Bregman response function, which minimizes the average output Bregman divergence over the training set, the reweighted loss of the group and a quadratic penalty on the parameter displacement.

```quote
The per-example loss $\ell(u,y)$ is twice differentiable and convex in the model output $u$. [...] Bae et al. (2022) show that damped-GGN influence estimates
approximate the parameter response defined by the proximal
Bregman response function (PBRF) to first order in the
reweighting strength. [...] Following this characterization, we use the nonlinear PBRF
response as our evaluation reference, rather than the
response to the reweighted training objective. [...] Convexity of the loss in its output and $\lambda>0$ ensure $G\succ 0$ (Martens, 2010).
```

## Remarks

This is the evaluation protocol of the empirical results of [[choi2026groups]], not a claim that the PBRF equals retraining on the reduced training set. The paper says the damped generalized Gauss-Newton estimate approximates the PBRF response to first order in the reweighting strength (Section 2.2).
