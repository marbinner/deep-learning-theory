---
type: result
summary: On flat Euclidean space under a norm-bounded threat model, the critical radius of the transport-inequality bound is scaled by a power of the dimension, and under the infinity norm by one over the square root of the dimension.
rigor: proved
kind: corollary
provenance: published
source: "[[dohmatob2019generalized]]"
locator: "Corollary 1, Section 2.3"
assumes: ["[[Class-conditional distributions satisfy a quadratic transport inequality]]"]
independent-of: [target, algorithm, architecture, initialization, objective, regime]
review: draft
---

Suppose the class-conditional distributions satisfy the [[Class-conditional distributions satisfy a quadratic transport inequality|quadratic transport inequality]] with scales $\kappa_k>0$ and the support of the class-conditional distribution of class $k$ is flat, with zero Ricci curvature. Fix $1\le \tau\le\infty$ and let $h$ be a classifier whose standard accuracy on class $k$ satisfies $\operatorname{acc}(h\mid k)<1$. Define the critical radius

$$\varepsilon_{\tau,k}(h)=\varepsilon_k(h)\,d^{1/\tau-1/2},$$

where $\varepsilon_k(h)=\kappa_k\sqrt{2\log(1/\operatorname{err}(h\mid k))}$ and $d$ is the input dimension. For the $\ell_{\tau}$ threat model in $\mathbb{R}^d$, if $\varepsilon\ge\varepsilon_{\tau,k}(h)$ then the robust accuracy on class $k$ satisfies

$$\operatorname{acc}_\varepsilon(h\mid k)\le\min\left\{\operatorname{acc}(h\mid k),\ \exp\left(-\frac{d^{1-2/\tau}\bigl(\varepsilon-\varepsilon_{\tau,k}(h)\bigr)^2}{2\kappa_k^2}\right)\right\}.$$

For $\tau=\infty$ this gives $\varepsilon_{\infty,k}(h)=\varepsilon_k(h)/\sqrt{d}$ and the exponent $-\frac{d}{2\kappa_k^2}(\varepsilon-\varepsilon_{\infty,k}(h))^2$.

> [!notation]
> - $h$ — a classifier.
> - $\tau$ — the order of the $\ell_{\tau}$ norm of the threat model, between one and infinity.
> - $\kappa_k$ — the concentration scale of the class-conditional distribution of class $k$.
> - $\operatorname{acc}$ — the standard accuracy of a classifier on a class.
> - $\operatorname{err}$ — the standard error of a classifier on a class.
> - $\varepsilon$ — the perturbation radius and the variable of a critical radius for a classifier on a class.
```quote
#### Corollary 1 (Strong “No Free Lunch” Theorem on flat space) .

Let $1\leq q\leq\infty$, and define

$\displaystyle\epsilon_{q}(h|k):=\epsilon(h|k)p^{\frac{1}{q}-\frac{1}{2}}\approx p^{\frac{1}{q}-\frac{1}{2}}\sigma_{k}\Phi^{-1}(\acc(h|k)).$

(11)

If in addition to the assumptions of Theorem
2 the conditional data manifold $\mathcal{X}_{k}$ is flat, i.e
$\operatorname{Ric}_{\mathcal{X}_{k}}=0$, then for the $\ell_{q}$ threat model,
we have

(A1) Adversarial robustness accuracy: If $\epsilon\geq\epsilon_{q}(h|k)$, then

$\displaystyle\acc_{\epsilon}(h|k)\leq\min(\acc(h|k),e^{-\frac{p^{1-2/q}}{2\sigma_{k}^{2}}(\epsilon-\epsilon_{q}(h|k))^{2}}).$

(12)
```

## Proof

In the source, Section 2.3 and Appendix A. On flat Euclidean space the geodesic distance is the Euclidean $\ell_2$ distance, and the volume of a Euclidean ball is a factor of $1/\sqrt{d}$ times its intersection with an axis, which converts the geodesic critical radius into the $\ell_{\tau}$ radius by the factor $d^{1/\tau-1/2}$; the Gaussian tail exponent acquires the inverse factor $d^{1-2/\tau}$. The $\ell_\infty$ case is $\tau=\infty$.

## Remarks

- The source writes the input dimension as `p` and the norm order as `q`; this note writes the input dimension $d$, as the wiki does, and writes the norm order $\tau$.
- The dimension enters only through the relation between the Euclidean norm of the concentration inequality and the adversary's norm. In the $\ell_\infty$ norm the critical radius is smaller by $\sqrt{d}$ than in the Euclidean norm, so in high dimension an $\ell_\infty$ adversary need only perturb by a small fraction of the concentration scale before the Gaussian tail bound applies.
- The flat-space corollary applies in particular to elliptical Gaussians on $\mathbb{R}^d$ ([[dohmatob2019generalized]], Section 2.5.2). The two concentric spheres are spheres of positive Ricci curvature and are handled by the curved-space theorem, not by this flat-space corollary.
