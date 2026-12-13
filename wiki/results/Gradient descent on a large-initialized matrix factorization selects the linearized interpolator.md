---
type: result
summary: On matrix sensing through a large-initialized two-layer linear network, the endpoint of deterministic gradient descent approaches the interpolator of the linearized model determined by the initialization, which stays far from the target.
rigor: proved
kind: theorem
provenance: published
source: "[[stephanovitch2026label]]"
locator: "Proposition 2"
assumes: ["[[Matrix sensing (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Full-row-rank common initialization of a matrix factorization]]", "[[Gaussian sensing matrices]]"]
independent-of: []
shows: ["[[Implicit bias]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] of a fixed nonzero target $M_\star \in \mathbb{R}^{d_1 \times d_2}$ of rank $r$ from $n$ measurements $y = \mathcal{A}(M_\star)$ whose sensing instance $\mathcal{A}$ has full row rank, with the sensing matrices having independent standard Gaussian entries in the second half of the statement, and with the predicting matrix written as a product $M = UV^\top$ of factors of width $m \ge d_1 + d_2$, trained on the [[Squared loss|squared loss]] with [[No explicit regularization|no explicit penalty]]. Hold the normalized factors and the initial product of a [[Full-row-rank common initialization of a matrix factorization|common full-row-rank initialization]] fixed, and let the scale $\alpha$ of the initialization grow, with the effective step $2\alpha^2\eta$ small and fixed. Then the endpoint $\widehat{M}_{\mathrm{GD}}$ of [[Gradient descent (definition)|deterministic gradient descent]] satisfies

$$\left\lVert\widehat{M}_{\mathrm{GD}}-M_{\mathrm{lin}}\right\rVert_{\mathrm{F}}=O(\alpha^{-2})\qquad\text{as }\alpha\to\infty,$$

where $M_{\mathrm{lin}}$ is the exact-fit endpoint of the linear iteration with the fixed preconditioner $\mathcal{G}_0(N) = \frac{1}{2}(P_0 N + N Q_0)$,

$$M_{\mathrm{lin}}=M_0+\mathcal{G}_{0}\mathcal{A}^\dagger\bigl(\mathcal{A}\mathcal{G}_{0}\mathcal{A}^\dagger\bigr)^{-1}\bigl(y-\mathcal{A}(M_0)\bigr),$$

and the same asymptotic statement holds for the endpoint of gradient flow. Moreover, under Gaussian sensing with $n \le d_1 d_2 / 2$, with high probability

$$\left\lVert M_{\mathrm{lin}}-M_\star\right\rVert_{\mathrm{F}}\geq\frac{1}{\sqrt{8}\,\kappa_{\mathrm{init}}}\left\lVert M_\star-M_0\right\rVert_{\mathrm{F}}.$$

```quote
###### Proposition 2 (Deterministic training selects the linearized interpolator).

Fix a sensing instance for which $\mathcal{A}$ has full row rank. Holding $P_{0},Q_{0},M_{0}$ fixed and increasing the scale $\alpha$, for a sufficiently small fixed effective step $2\alpha^{2}\eta$, the endpoint $\widehat{M}_{\rm GD}$ of deterministic gradient descent satisfies [...] The same asymptotic statement holds for the endpoint of gradient flow. Moreover, under Gaussian sensing, if $n\leq d_{1}d_{2}/2$, then with high probability [...] Precise finite-$\alpha$ statements are given in Propositions 8 and 9.
```

> [!notation]
> - $M_\star$ — the target matrix that the measurements determine; the source writes it `M_{\star}`.
> - $r$ — the rank of the target matrix.
> - $U$ — the left factor of the product, of size $d_1 \times m$.
> - $V$ — the right factor of the product, of size $d_2 \times m$.
> - $M_{\mathrm{lin}}$ — the exact-fit endpoint of the linearized dynamics: the interpolator the factorization approaches when the scale of the initialization goes to infinity.
> - $\widehat{M}$ — a matrix estimate of the target; the subscript names the algorithm that produced it, `${\mathrm{GD}}$` for gradient descent.
> - $P_0$, $Q_0$ — the normalized row Gram matrices of the two initial factors, $U_0 U_0^\top / \alpha^2$ and $V_0 V_0^\top / \alpha^2$.
> - $\mathcal{G}_0$ — the fixed linear preconditioner of the linearized dynamics, $\mathcal{G}_0(N) = \frac{1}{2}(P_0 N + N Q_0)$.
> - $N$ — a matrix argument of the preconditioner $\mathcal{G}_0$.
> - $\mathcal{A}^\dagger$ — the adjoint of the measurement operator; the source writes it `$\mathcal{A}^{*}$`.
> - $\alpha$ — the scale of the initialization, measured by the smallest singular values of the factors.
> - $\kappa_{\mathrm{init}}$ — the condition number of the initialization: the ratio of the largest to the smallest squared singular values of the two factors.
> - $M_0$ — the initial product $U_0 V_0^\top$ of the common initialization.
> - $\mathrm{F}$ — the label of the Frobenius norm: $\lVert \cdot \rVert_{\mathrm{F}}$ is the Frobenius norm of a matrix.

## Proof

Appendix B of the source (Propositions 8 and 9 carry the finite-$\alpha$ statements). At a large scale the rescaled factors $U U^\top / \alpha^2$ and $V V^\top / \alpha^2$ barely move during the fast fitting phase, so the product follows, up to $O(\alpha^{-2})$, the linear iteration $M_{k+1} \simeq M_k - 2\alpha^2 \eta\, \mathcal{G}_0(\nabla \ell(M_k))$ of Equation (9) of the source, whose exact-fit endpoint is $M_{\mathrm{lin}}$ of Equation (10); the lower bound on $\lVert M_{\mathrm{lin}} - M_\star \rVert_{\mathrm{F}}$ is Equation (12) of the source.

## Remarks

- The source says Proposition 2 establishes part (a) of [[Label-noise SGD recovers a low-rank matrix that gradient descent does not]], and states the analogy with the kernel or lazy regime of large initialization in homogeneous models (Section 3.1 of [[stephanovitch2026label]]).
- The conclusion is an asymptotic one in the scale: the precise finite-$\alpha$ statements are the source's Propositions 8 and 9.
- The proposition names the interpolator that large-initialized deterministic training selects, which is the [[Implicit bias]] the separation theorem contrasts with the target that label-noise SGD reaches.