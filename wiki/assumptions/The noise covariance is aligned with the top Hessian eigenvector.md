---
type: assumption
summary: "The noise covariance puts at least a fixed fraction of its trace along the top eigenvector of the Hessian, proportional to that eigenvalue relative to the Hessian trace."
axis: algorithm
source: "[[zhu2019anisotropic]]"
locator: "Section 3.2, Proposition 1, condition (2)"
review: draft
---

Let $H$ be the symmetric positive semi-definite Hessian at a minimum, with eigenvalues $\lambda_1\ge\lambda_2\ge\dots$ and corresponding unit eigenvectors $u_i$. The noise covariance $C$ is positive semi-definite and aligned with $H$: for some projection coefficient $a>0$,

$$u_1^\top C u_1\ge a\,\lambda_1\,\frac{\operatorname{tr}(C)}{\operatorname{tr}(H)}.$$

```quote
(2) $\Sigma$ is “aligned” with $H$.
Let $u_{i}$ be the corresponding unit eigenvector of eigenvalue $\lambda_{i}$, for some projection coefficient $a>0$,

$$u_{1}^{T}\Sigma u_{1}\geq a\lambda_{1}\frac{\text{Tr}\Sigma}{\text{Tr}H};$$
```

> [!notation]
> - $C$ — the positive semi-definite noise covariance matrix of the continuous-time dynamics; the source writes it `$\Sigma$`, which the wiki reserves for the covariance of the inputs.
> - $\lambda_1$ — the largest eigenvalue of $H$.
> - $u_i$ — the unit eigenvectors of $H$; $u_1$ belongs to the largest eigenvalue $\lambda_1$.
> - $a$ — the positive projection coefficient.

## Remarks

- The source notes that the condition holds if the largest eigenvalue of $C$ is proportional to $\lambda_1$ and the corresponding eigenvectors have a non-vanishing inner product (Section 3.2).
- Together with [[The Hessian at a minimum is ill-conditioned]] it is the setting of the anisotropic-noise comparison; the isotropic covariance used for the comparison is $\bar C=\frac{\operatorname{tr}(C)}{p}I_p$.
