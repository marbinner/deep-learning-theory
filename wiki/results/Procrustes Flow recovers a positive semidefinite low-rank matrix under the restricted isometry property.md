---
type: result
summary: For a positive semidefinite target of rank r, Procrustes Flow reaches a neighbourhood of the target by projected-gradient steps and then converges to it at a geometric rate, under a restricted isometry property of order six times the rank.
rigor: proved
kind: theorem
provenance: published
source: "[[tu2016lowrank]]"
locator: "Theorem 3.2"
assumes: ["[[Matrix sensing (definition)]]", "[[Low-rank positive semidefinite target matrix]]", "[[Restricted isometry property of order six times the rank]]", "[[Procrustes Flow (definition)]]"]
independent-of: [architecture, regime]
about: ["[[Matrix sensing]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Let $Z^\star = U^\star U^{\star\top} \in \mathbb{R}^{D \times D}$ be a [[Low-rank positive semidefinite target matrix|positive semidefinite target of rank exactly $r$]], with condition number

$$\kappa = \frac{\lambda_{\max}(Z^\star)}{\lambda_{\min}(Z^\star)} ,$$

and let the measurements be exact, $v = \mathcal{A}(Z^\star)$. Suppose the measurement operator satisfies the [[Restricted isometry property of order six times the rank]]. Run [[Procrustes Flow (definition)|Procrustes Flow]] with step sizes $\nu_\tau = 1/k$ in the initialization and $T_0 \ge \log(\sqrt{r}\,\kappa) + 2$ projected-gradient steps. Then the factor $U_0$ that the initialization returns satisfies

$$\operatorname{dist}(U_0, U^\star) \le \frac{1}{4} \sqrt{\lambda_{\min}(Z^\star)} ,$$

and gradient descent with a constant step size $\mu \le 36/425$, starting from any factor at that distance, satisfies

$$\operatorname{dist}(U_\tau, U^\star) \le \frac{1}{4} \left( 1 - \frac{8}{25} \frac{\mu}{\kappa} \right)^{\tau/2} \sqrt{\lambda_{\min}(Z^\star)} .$$

```quote
Let $\bm{M}\in\mathbb{R}^{n\times n}$ be an arbitrary rank-$r$ symmetric positive semidefinite matrix with singular values $\sigma_{1}(\bm{M})\geq\sigma_{2}(\bm{M})\geq...\geq\sigma_{r}(\bm{M})>0$ and condition number $\kappa=\sigma_{1}(\bm{M})/\sigma_{r}(\bm{M})$. Assume $\bm{M}=\bm{XX}^{\mathsf{T}}$ for some $\bm{X}\in\mathbb{R}^{n\times r}$ and let $\bm{b}=\mathcal{A}(\bm{M})\in\mathbb{R}^{m}$ be $m$ linear measurements. Furthermore, assume the mapping $\mathcal{A}$ obeys rank-$6r$ RIP with RIP constant $\delta_{6r}\leq 1/10$. Also let $\alpha_{\tau}=1/m$ for all $\tau=1,2,\ldots$. Then, using $T_{0}\geq\log(\sqrt{r}\kappa)+2$ iterations of the initialization phase of Procrustes Flow as stated in Algorithm 1 yields a solution $\bm{U}_{0}$ obeying

$\displaystyle\emph{dist}\left(\bm{U}_{0},\bm{X}\right)\leq\frac{1}{4}\sigma_{r}(\bm{X}).$

(3.3)

Furthermore, take a constant step size $\mu_{\tau}=\mu$ for all $\tau=1,2,\ldots$, with $\mu\leq 36/425$. Then, starting from any initial solution obeying (3.3), the $\tau$-th iterate of Algorithm 1 satisfies

$\displaystyle\emph{dist}\left(\bm{U}_{\tau},\bm{X}\right)\leq\frac{1}{4}\left(1-\frac{8}{25}\frac{\mu}{\kappa}\right)^{\frac{\tau}{2}}\sigma_{r}(\bm{X}).$
```

> [!notation]
> - $\kappa$ — the condition number of the target, the ratio of its largest to its smallest eigenvalue.

## Proof

In the source, Section 5. The initialization is a projected gradient method on the rank-$r$ matrices; the proof shows that one step moves the matrix into a region where the error is comparable to the smallest singular value of the target, and that further steps contract it, using the restricted isometry property to compare the error of the matrix with the error of its measurements ([[tu2016lowrank]], Section 5.3). The convergence of the gradient-descent phase is proved by a descent lemma: the step size is chosen so that the error contracts by the factor $1 - (8/25)\mu/\kappa$ every two steps ([[tu2016lowrank]], Section 5.2).

## Remarks

- The source states the theorem with the constant at most one tenth; this note requires it to be strictly below one tenth, which is the condition under which the convex estimator also recovers the target ([[Nuclear norm minimization recovers a low-rank matrix under the restricted isometry property]]).
- The target must have rank exactly $r$: the smallest eigenvalue of $Z^\star$ is in the bounds, and the condition number enters the number of initialization steps and the rate.
- The conclusion is about the factors, up to the rotation that leaves $U U^\top$ unchanged, and it is stated in the distance $\operatorname{dist}$, not in the Frobenius distance between $Z_\tau = U_\tau U_\tau^\top$ and $Z^\star$. The source bounds the latter by the former in its Eq. (3.8).
- The theorem needs a specific initialization and a step size that the analysis chooses, not an arbitrary start or an arbitrary step size.
- The source writes the target as `M`, its factor as `X`, its side length as `n`, the number of measurements as `m` and the singular values as `σ_i(M)`; this note writes $Z^\star$, $U^\star$, $D$, $k$ and the eigenvalues $\lambda_{\max}$, $\lambda_{\min}$, since $\sigma$ is the standard deviation of the wiki.
