---
type: result
summary: In over-parameterized Gaussian matrix sensing through a two-layer linear network, gradient descent from a large initialization does not recover the low-rank target, while label-noise SGD recovers it to any fixed relative accuracy.
rigor: proved
kind: theorem
provenance: published
source: "[[stephanovitch2026label]]"
locator: "Theorem 1"
assumes: ["[[Matrix sensing (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Label-noise stochastic gradient descent]]", "[[Gradient descent (definition)]]", "[[Full-row-rank common initialization of a matrix factorization]]", "[[Gaussian sensing matrices]]", "[[More parameters than samples]]", "[[Noiseless labels]]"]
independent-of: []
about: ["[[Matrix sensing]]"]
shows: ["[[Implicit bias]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] of a fixed nonzero target $M_\star \in \mathbb{R}^{d_1 \times d_2}$ of rank $r$ from $n$ noiseless Gaussian measurements, with the predicting matrix written as a product of two factors $M = UV^\top$ of width $m \ge d_1 + d_2$, trained on the [[Squared loss|squared loss]] with [[No explicit regularization|no explicit penalty]]. There are constants $c, C > 0$ such that if $Cr(d_1 + d_2) \le n \le d_1 d_2 / 2$, then with probability at least $1 - C\mathrm{e}^{-cn}$ over the sensing matrices, for every $\varepsilon, \delta, \sigma \in (0, 1)$, from a [[Full-row-rank common initialization of a matrix factorization|common full-row-rank initialization]] and a sufficiently small step size $\eta$:

- **(a)** If the initialization scale $\alpha_{\mathrm{init}}$ is sufficiently large relative to $\kappa_{\mathrm{init}}$ and the fixed problem parameters, then [[Gradient descent (definition)|deterministic full-batch gradient descent]] converges to an exact interpolator $\widehat{M}_{\mathrm{GD}}$ with

$$\left\lVert\widehat{M}_{\mathrm{GD}}-M_\star\right\rVert_{\mathrm{F}}\geq\frac{1}{4\sqrt{2}\,\kappa_{\mathrm{init}}}\,\left\lVert M_\star-M_0\right\rVert_{\mathrm{F}};$$

- **(b)** There is a finite $N_\eta$ such that [[Label-noise stochastic gradient descent|label-noise SGD]] run for $N_\eta$ iterations has terminal product $\widehat{M}_{\mathrm{noise}} = U_{N_\eta}V_{N_\eta}^\top$ with

$$\mathbb{P}\!\left(\frac{\left\lVert\widehat{M}_{\mathrm{noise}}-M_\star\right\rVert_{\mathrm{F}}}{\left\lVert M_\star\right\rVert_{\mathrm{F}}}\leq\varepsilon\right)\geq 1-\delta,$$

the probability being over the sampled indices and label perturbations, conditional on the sensing matrices.

```quote
#### Theorem 1 .

There exist $c,C>0$ such that if $Cr(d_{1}+d_{2})\leq n\leq\frac{d_{1}d_{2}}{2}$, then with probability at least $1-Ce^{-cn}$ over the sensing matrices, for every $\varepsilon,\delta,\sigma\in(0,1)$, the following holds from the common initialization (2) provided $\eta>0$ is sufficiently small:

- (a)

If $\alpha_{\rm init}$ is sufficiently large relative to $\kappa_{\rm init}$ and the fixed problem parameters, then deterministic full-batch gradient descent converges to an exact interpolator $\widehat{M}_{\rm GD}$ satisfying

$$\left\lVert\widehat{M}_{\rm GD}-M_{\star}\right\rVert_{\mathrm{F}}\geq\frac{1}{4\sqrt{2}\,\kappa_{\rm init}}\,\left\lVert M_{\star}-M_{0}\right\rVert_{\mathrm{F}}.$$

- (b)

There exists $N_{\eta}<\infty$ such that label noise SGD run for $N_{\eta}$ iterations has terminal product $\widehat{M}_{\rm noise}=U_{N_{\eta}}V_{N_{\eta}}^{\mathsf{T}}$ satisfying

$$\mathbb{P}\!\left(\frac{\left\lVert\widehat{M}_{\rm noise}-M_{\star}\right\rVert_{\mathrm{F}}}{\left\lVert M_{\star}\right\rVert_{\mathrm{F}}}\leq\varepsilon\right)\geq 1-\delta.$$

The probability in this display is conditional on the sensing matrices and is over the sampled indices and label perturbations.
```

> [!notation]
> - $M_\star$ — the target matrix of rank $r$ that the measurements determine; the source writes it `M_{\star}`.
> - $c$, $C$ — numerical constants of the theorem, independent of the problem sizes.
> - $\delta$ — a failure probability.
> - $\varepsilon$ — the target relative accuracy of the recovery.
> - $\widehat{M}$ — a matrix estimate of the target; the subscript names the algorithm that produced it, `${\mathrm{GD}}$` for gradient descent and `${\mathrm{noise}}$` for label-noise SGD.
> - $U$, $V$ — the two factor matrices of width $m$ whose product is the predicting matrix; this note writes them as in [[Matrix sensing (definition)]], with $U$ of size $d_1 \times m$ and $V$ of size $d_2 \times m$.
> - $\alpha_{\mathrm{init}}$ — the initialization scale: the smallest singular value of either initial factor.
> - $\kappa_{\mathrm{init}}$ — the condition number of the initialization: the ratio of the largest to the smallest squared singular values of the two factors.
> - $M_0$ — the initial product $U_0 V_0^\top$ of the common initialization.
> - $N_\eta$ — the number of label-noise SGD iterations the theorem runs, finite for each step size.
> - $\mathrm{F}$ — the label of the Frobenius norm: $\lVert \cdot \rVert_{\mathrm{F}}$ is the Frobenius norm of a matrix.
> - $s$ — a fixed time on the slow scale of the sharpness flow, in units of $\eta^2$; distinct from the training sample, which this note does not use.

## Proof

In the source, Sections 2 to 4 and Appendices B to D. The two branches are proved separately. Deterministic training tracks a linearized interpolator determined by the initialization, and that interpolator stays far from the target ([[Gradient descent on a large-initialized matrix factorization selects the linearized interpolator]], Proposition 2 of the source). Label noise keeps the iterates moving on the interpolation manifold: on the slow time scale $\eta^2$ they follow a sharpness flow whose Laplacian is an explicit function of the factors, whose minimizers over the interpolators are the minimizers of a data-weighted nuclear norm with the target as its unique minimizer, and which itself converges to the target (Propositions 3, 4, 5 and 6 of the source; the flow is [[The sharpness flow of label noise reaches the target of matrix sensing]]).

## Remarks

- The two branches hold from the same initialization and the same step size, and the separation is therefore about the algorithm alone: the data, the architecture and the initialization are fixed across it.
- The GD branch needs a large initialization relative to the spectral shape of the factors; the noise branch needs no large initialization, only that the stacked factors have full row rank. The source notes that every fixed $M_0$ admits such factorizations at arbitrarily large $\alpha_{\rm init}$ (Lemma 11 of the source).
- The recovery branch is asymptotic in the step size: the description of the iterates by the sharpness flow holds as $\eta \to 0$ with the number of steps of order $\eta^{-2}$, under the regularity conditions the source verifies in its Appendix D.
- The separation uses the over-parameterized two-layer parameterization: the companion result [[Label-noise SGD on a one-layer linear matrix model never recovers the target]] shows that label-noise SGD on the matrix itself never recovers, at any step size.
- The source presents this as, to the best of its knowledge, the first proof of a strict benefit to generalization due to stochasticity for two-layer linear networks, beyond the separations demonstrated for diagonal networks (Section 1.1 of [[stephanovitch2026label]]).