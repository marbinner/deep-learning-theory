---
type: result
summary: Under exact invariance and standard M-estimator regularity, orbit averaging leaves the mean unchanged and removes the gradient variation along each orbit from the asymptotic covariance.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2020group]]"
locator: "Theorem 7"
assumes: ["[[Exact invariance in distribution]]", "[[Orbit-averaged loss]]"]
independent-of: [target, architecture, initialization, regime]
about: ["[[Data augmentation theory]]"]
review: draft
---

Let $\Phi(\theta,x)$ be the loss at parameters $\theta$ on an input $x$. Let $\hat\theta_{\mathrm{erm}}$ minimize the empirical risk of $\Phi$, and let $\hat\theta_{\mathrm{aug}}$ minimize the empirical risk of the [[Orbit-averaged loss|orbit-averaged loss]]. Under [[Exact invariance in distribution]] and the regularity conditions of [[chen2020group]], both estimators are asymptotically normal in the under-parameterized regime with $d$ and $p$ fixed and $n\to\infty$. Their asymptotic covariance matrices are

$$C_0=V_{\theta_0}^{-1}\mathbb{E}_x[\nabla_x\Phi(\theta_0,x)\nabla_x\Phi(\theta_0,x)^\top]V_{\theta_0}^{-1},$$

$$C_{\mathrm{aug}}=C_0-V_{\theta_0}^{-1}\mathbb{E}_x[\Sigma_{\mathrm{orb}}]V_{\theta_0}^{-1}\preceq C_0,$$

where the subtracted matrix $\Sigma_{\mathrm{orb}}$ is the covariance over $g$ of the gradient $\nabla_x\Phi(\theta_0,gx)$, taken with the input $x$ held fixed; it is positive semidefinite, so $C_{\mathrm{aug}}$ is no larger than $C_0$ in the positive semidefinite order.

Consequently, the asymptotic relative efficiency is

$$\mathrm{RE}=\frac{\operatorname{tr}(C_0)}{\operatorname{tr}(C_{\mathrm{aug}})}\ge 1,$$

with strict gain whenever the average orbit covariance of the loss gradient is nonzero.

```quote
Assume $\Theta$ is open and the conditions in Lemma 6 hold. [...] Therefore, both $\widehat{\theta}_{n}$ and $\widehat{\theta}_{n,G}$ are asymptotically normal: [...] where the covariance is given by [...] As a consequence, the asymptotic relative efficiency of $\widehat{\theta}_{n,G}$ compared to $\widehat{\theta}_{n}$ is $\textnormal{RE}=\frac{\operatorname{tr}(\Sigma_{0})}{\operatorname{tr}(\Sigma_{G})}\geq 1.$
```

> [!notation]
> - $\Phi(\theta,x)$ — the loss at parameters $\theta$ on input $x$; the source writes `L` for it.
> - $\mathcal{P}$ — the parameter space; the source writes `\Theta` for it.
> - $\hat\theta_{\mathrm{erm}}$ — the unaugmented M-estimator.
> - $\hat\theta_{\mathrm{aug}}$ — the M-estimator trained on the orbit-averaged loss.
> - $C_0$ — the asymptotic covariance of the unaugmented estimator.
> - $C_{\mathrm{aug}}$ — the asymptotic covariance of the augmented estimator.
> - $\Sigma_{\mathrm{orb}}$ — the covariance over $g$ of the input-gradient at the unaugmented minimizer, with the input held fixed.
> - $V_{\theta_0}$ — the Hessian of the population risk at its minimizer.
> - $\mathrm{RE}$ — the asymptotic relative efficiency, the ratio of the two covariance traces.


## Proof

[[chen2020group]], Theorem 7 and Appendix A.3. The proof uses Lemma 1 to identify the orbit average as a conditional expectation and then the Bahadur representations of the two M-estimators; the subtracted term is the conditional variance of the gradient along the orbit.

## Remarks

- The covariance identity is exact in the asymptotic regime; the relative-efficiency inequality follows because the subtracted matrix is positive semidefinite.
- The source's regularity conditions include a well-separated population minimizer, a uniform weak law of large numbers, differentiability and a second-order Taylor expansion with nonsingular Hessian; Lemma 6 shows that exact invariance carries these conditions to the augmented loss.
- The result does not say that every augmentation helps: the gain is governed by the orbit variation of the gradient, and exact invariance is the key distributional condition.