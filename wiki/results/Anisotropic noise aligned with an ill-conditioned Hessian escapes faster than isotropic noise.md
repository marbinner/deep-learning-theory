---
type: result
summary: "For an ill-conditioned positive semi-definite Hessian and noise aligned with its top eigenvector, the short-time escaping-efficiency ratio to isotropic noise of the same trace is order a p to the 2 beta minus 1."
rigor: proved
kind: proposition
provenance: published
source: "[[zhu2019anisotropic]]"
locator: "Section 3.2, Proposition 1, Eq. (17), proved in Appendix A.3"
assumes: ["[[Quadratic loss near a minimum]]", "[[Gaussian gradient noise with a constant covariance]]", "[[The Hessian at a minimum is ill-conditioned]]", "[[The noise covariance is aligned with the top Hessian eigenvector]]", "[[Small constant learning rate]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Escaping efficiency of a minimum under SGD]]"]
proof-uses: ["[[The escaping efficiency of a quadratic minimum is set by the trace of the Hessian times the noise covariance]]"]
quantity: ["[[Escaping efficiency of a minimum under SGD]]"]
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let $H$ be the positive semi-definite Hessian at a quadratic minimum and $C$ the positive semi-definite noise covariance, both of size $p\times p$. Suppose [[The Hessian at a minimum is ill-conditioned|the Hessian is ill-conditioned]] with eigenvalues $\lambda_1\ge\dots\ge\lambda_p\ge0$, a few large eigenvalues and $\lambda_{k+1},\dots,\lambda_p<\lambda_1 p^{-\beta}$ for $\beta>\frac{1}{2}$, and suppose $C$ is [[The noise covariance is aligned with the top Hessian eigenvector|aligned with the top Hessian eigenvector]] for some $a>0$. Let $\bar C=\frac{\operatorname{tr}(C)}{p}I_p$ be the isotropic covariance with the same trace. Then at short times, when the escaping efficiency is proportional to $\operatorname{tr}(HC)$ by [[The escaping efficiency of a quadratic minimum is set by the trace of the Hessian times the noise covariance]], the ratio of the escaping efficiency of $C$ to that of $\bar C$ is

$$\frac{\operatorname{tr}(HC)}{\operatorname{tr}(H\bar C)}=O\bigl(a\,p^{2\beta-1}\bigr).$$

```quote
Assume $H_{D\times D}$ and $\Sigma_{D\times D}$ are semi-positive definite. If

(1) $H$ is ill-conditioned. Let $\lambda_{1}\geq\lambda_{2}\geq\dots,\geq\lambda_{D}\geq 0$ be the eigenvalues of $H$ in descent order, and for some constant $k\ll D$ and $d>\frac{1}{2}$,

$$\lambda_{1}>0,\qquad\lambda_{k+1},\lambda_{k+2},\dots,\lambda_{D}<\lambda_{1}D^{-d};$$ (15)

(2) $\Sigma$ is “aligned” with $H$. Let $u_{i}$ be the corresponding unit eigenvector of eigenvalue $\lambda_{i}$, for some projection coefficient $a>0$,

$$u_{1}^{T}\Sigma u_{1}\geq a\lambda_{1}\frac{\text{Tr}\Sigma}{\text{Tr}H};$$ (16)

then for such $\Sigma$ and its isotropic equivalence $\bar{\Sigma}=\frac{\text{Tr}\Sigma}{D}I$ under constraint Eq. (14), we have the follow ratio describing their difference in term of escaping efficiency,

$$\frac{\text{Tr}\left(H\Sigma\right)}{\text{Tr}(H\bar{\Sigma})}=\mathcal{O}\left(aD^{(2d-1)}\right),\quad d>\frac{1}{2}.$$ (17)
```

> [!notation]
> - $C$ — the positive semi-definite noise covariance matrix of the continuous-time dynamics; the source writes it `$\Sigma$`, which the wiki reserves for the covariance of the inputs.
> - $\bar C$ — the isotropic covariance with the same trace as $C$, equal to $\frac{\operatorname{tr}(C)}{p}I_p$.
> - $u_i$ — the unit eigenvectors of $H$; $u_1$ belongs to the largest eigenvalue $\lambda_1$.
> - $\lambda_1$ — the largest eigenvalue of $H$.
> - $\beta$ — the decay exponent of the remaining eigenvalues; the source writes it `$d$`.
> - $a$ — the positive projection coefficient measuring alignment.

## Proof

The source's proof (Appendix A.3) writes $\operatorname{tr}(HC)=\sum_i\lambda_i u_i^\top C u_i$, bounds it below using the alignment condition, and divides by $\operatorname{tr}(H\bar C)=\frac{\operatorname{tr}(C)}{p}\operatorname{tr}(H)$. The ill-conditioning bound gives an upper bound on $\operatorname{tr}(H)$, and substituting the largest and remaining eigenvalues gives the displayed order.

## Remarks

- The source's `D` is the parameter count, written $p$ here, and its exponent `d` is written $\beta$ so as not to clash with the input dimension.
- The source's proof derives the comparison through a chain of lower bounds and records the result in order notation as above; the quote keeps its notation and the statement here keeps the same order claim.
- The source motivates the two matrix conditions with the Hessian spectrum of over-parameterized networks and with its Propositions 2 and 3, which show approximate alignment for a one-hidden-layer network with fixed output layer (Section 4).
