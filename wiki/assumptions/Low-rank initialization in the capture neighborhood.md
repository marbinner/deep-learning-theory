---
type: assumption
summary: The gradient flow starts from a factor of rank at least the target's effective rank, with norm bounded by xi, close enough to the zero-training-error set in training error, test error or distance.
axis: initialization
source: "[[eftekhari2020limitations]]"
locator: "Assumption 3.1(iv)-(v)"
uses: ["[[Matrix factorization regression]]", "[[Effective rank in matrix sensing]]"]
review: draft
---

The initialization $U_0 \in \mathbb{R}^{D \times r}$ of gradient flow on [[Matrix factorization regression|matrix sensing]] satisfies:

1. its rank is at least the [[effective rank in matrix sensing|effective rank]] of the target, $\operatorname{rank}(U_0) \ge \operatorname{effrank}(Z^\star)$;
2. its spectral norm is bounded, $\lVert U_0 \rVert \le \xi$;
3. at least one of the following three inequalities holds:
   - initial training error,
     $$\lVert \mathcal{A}(U_0 U_0^\top) - v \rVert < \frac{a_k(\mathcal{M})\,a_{\min}(\mathcal{M})\,\alpha}{4 \lVert \mathcal{A} \rVert};$$
   - initial test error,
     $$\lVert U_0 U_0^\top - Z^\star \rVert_{\mathrm{F}} < \frac{a_k(\mathcal{M})\,a_{\min}(\mathcal{M})\,\alpha}{4 \lVert \mathcal{A} \rVert^2};$$
   - initial distance to $\mathcal{M}$,
     $$\operatorname{dist}(U_0, \mathcal{M}) < \frac{a_k(\mathcal{M})}{4 \lVert \mathcal{A} \rVert} \min\left(1, \frac{a_{\min}(\mathcal{M})\,\alpha}{4\xi \lVert \mathcal{A} \rVert}\right).$$

Here $\mathcal{M} = \{U : \mathcal{A}(UU^\top) = v,\; \lVert U \rVert \le \xi\}$ is the zero-training-error set, $a_k(\mathcal{M}) := \min_{U \in \mathcal{M}} a_k(\Delta \mapsto \mathcal{A}(\Delta U^\top))$ is the smallest $k$-th singular value of the linearized measurement map over $\mathcal{M}$, and $a_{\min}(\mathcal{M}) := \min_{U \in \mathcal{M}} a_{\min}(U)$ is the smallest nonzero singular value of the factors in $\mathcal{M}$.

```quote
(iv)

Assume that $\mathrm{rank}(U_{0})\geq\mathrm{effrank}(X^{\natural})$,

(v)

Recall $\xi$ from (model). Assume that $U_{0}$ satisfies $\|U_{0}\|\leq\xi$ and any of the inequalities

$\displaystyle\|\mathcal{A}(U_{0}U_{0}^{\top})-b\|_{2}<\frac{\sigma_{m}(\mathcal{M}_{b})\sigma_{\min}(\mathcal{M}_{b})\alpha}{4\|\mathcal{A}\|},\qquad\text{(initial training error)}$ (6a)

$\displaystyle\|U_{0}U_{0}^{\top}-X^{\natural}\|_{\mathrm{F}}<\frac{\sigma_{m}(\mathcal{M}_{b})\sigma_{\min}(\mathcal{M}_{b})\alpha}{4\|\mathcal{A}\|^{2}},\qquad\text{(initial test error)}$ (6b)

$\displaystyle\operatorname{dist}(U_{0},\mathcal{M}_{b})<\frac{\sigma_{m}(\mathcal{M}_{b})}{4\|\mathcal{A}\|}\min\left(1,\frac{\sigma_{\min}(\mathcal{M}_{b})\alpha}{4\xi\|\mathcal{A}\|}\right).\qquad\text{(initial distance to \(\mathcal{M}_{b}\))}$ (6c)

Above, $\sigma_{m}(\mathcal{M}_{b}):=\min\{\sigma_{m}(\Delta\rightarrow\mathcal{A}(\Delta U^{\top})):U\in\mathcal{M}_{b}\}$, where $\sigma_{m}(\cdot)$ returns the $m$th largest singular value of an operator. Also, $\sigma_{\min}(\mathcal{M}_{b}):=\min\{\sigma_{\min}(U):U\in\mathcal{M}_{b}\}$, where $\sigma_{\min}(\cdot)$ returns the smallest nonzero singular value of an operator. Lastly, $\alpha$ is the isometry constant and the operator norm of the linear operator $\mathcal{A}$ in (sense), respectively.
```

> [!notation]
> - $Z$ — the positive semidefinite matrix being recovered; $Z^\star$ is the target.
> - $r$ — the factorization dimension, the number of columns of $U$.
> - $\xi$ — the bound on the spectral norm of the target and of the factors in $\mathcal{M}$.
> - $\mathcal{M}$ — the zero-training-error set: the factors of norm at most $\xi$ whose product fits all measurements.
> - $\Delta$ — a perturbation matrix of the factor.
> - $\alpha$ — the isometry constant of the measurement operator.
> - $\mathrm{F}$ — the label of the Frobenius norm.
> - $a_k(\mathcal{M})$ — the smallest $k$-th singular value of the linearized measurement map $\Delta \mapsto \mathcal{A}(\Delta U^\top)$ over $U \in \mathcal{M}$.
> - $a_{\min}$ — the smallest nonzero singular value of a matrix; $a_{\min}(\mathcal{M}) = \min_{U \in \mathcal{M}} a_{\min}(U)$.
> - $\operatorname{dist}(U_0, \mathcal{M})$ — the distance from $U_0$ to the set $\mathcal{M}$, in the norm of the source.

## Remarks

- The source writes the side length as `d`, the factorization dimension as `p`, the measurements as `b`, the zero-training-error set as `\mathcal{M}_b`, the $k$-th singular value as `\sigma_m`, the smallest nonzero singular value as `\sigma_{\min}`, and the target as `X^{\natural}`; this note uses $D$, $r$, $v$, $\mathcal{M}$, $a_k$, $a_{\min}$ and $Z^\star$.
- The source calls this condition a capture neighborhood: it contains all matrices with zero training error, unlike the small Euclidean ball of local refinement results ([[eftekhari2020limitations]], Remark 3.8).
- The source says the neighborhood is difficult to estimate in practice, so the theorem it supports is primarily theoretical.
