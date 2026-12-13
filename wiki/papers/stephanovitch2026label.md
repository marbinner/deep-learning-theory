---
type: paper
title: "Label noise improves implicit regularization in linear networks for matrix sensing"
authors: [Arthur Stéphanovitch, Austin Stromme]
year: 2026
venue: "arXiv preprint, arXiv:2612.13581"
arxiv: "2612.13581"
summary: In over-parameterized matrix sensing through a two-layer linear network, gradient descent from a large initialization fails to recover a low-rank target, while SGD with label noise recovers it.
review: draft
---

> [!notation]
> - $M$ — the matrix being recovered in matrix sensing, of size $d_1 \times d_2$.
> - $U$ — the left factor of the matrix $M = UV^\top$.
> - $V$ — the right factor of the matrix $M = UV^\top$.
> - $r$ — the rank of the target matrix $M_\star$.
> - $C$ — a constant of the theorem, independent of the problem sizes.
> - $c$ — a constant of the theorem, independent of the problem sizes.
> - $\varepsilon$ — the target relative accuracy of the recovery.
> - $\kappa_{\rm init}$ — the condition number of the initialization: the ratio of the largest to the smallest squared singular values of the two factors.
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm of a matrix; the upright $\mathrm{F}$ labels it.
> - $\delta$ — a failure probability.
> - $\alpha$ — the scale of the initialization.
> - $Y$ — a point of the interpolation manifold along the sharpness flow.
> - $s$ — the slow time of the sharpness flow, in units of $\eta^2$; distinct from the training sample, which this note does not use.
> - $\operatorname{grad}_{\Gamma_y}$ — the gradient of a function projected onto the tangent space of the interpolation manifold $\Gamma_y$.
> - $\Gamma_y$ — the set of factor pairs whose product fits the measurements $y$.
> - $\Delta L$ — the Laplacian of the training loss, the trace of its Hessian.
> - $J$ — the explicit function of the factors whose twice-fold value is the Laplacian of the loss at an interpolator.

## What it shows

- In matrix sensing with $n$ Gaussian measurements of a rank-$r$ target $M_\star \in \mathbb{R}^{d_1 \times d_2}$, a two-layer linear network $M = UV^\top$ of width $m \ge d_1 + d_2$ trained on the noiseless labels with squared loss, there are constants $c, C > 0$ such that if $Cr(d_1+d_2) \le n \le d_1 d_2/2$ then with probability at least $1 - C\mathrm{e}^{-cn}$ over the sensing matrices and for every $\varepsilon, \delta, \sigma \in (0,1)$, from a common full-row-rank initialization and a sufficiently small step size, deterministic full-batch gradient descent from a sufficiently large initialization converges to an exact interpolator whose Frobenius error to the target is at least $\frac{1}{4\sqrt{2}\,\kappa_{\rm init}}\lVert M_\star - M_0 \rVert_{\mathrm{F}}$, while label-noise SGD, at a sufficiently small step size $\eta$ and within the sample range $Cr(d_1+d_2) \le n \le d_1 d_2 / 2$, reaches relative accuracy at most $\varepsilon$ with probability at least $1-\delta$ for any fixed initialization whose stacked factors have full row rank (Theorem 1, Section 2.2).
- The deterministic branch tracks a linearized interpolator determined by the initialization: as the initialization scale grows, the endpoint of gradient descent (or gradient flow) is within $O(\alpha^{-2})$ of $M_{\rm lin}$, and under Gaussian sensing $M_{\rm lin}$ stays at least $\frac{1}{\sqrt{8}\,\kappa_{\rm init}}\lVert M_\star - M_0 \rVert_{\mathrm{F}}$ from the target (Proposition 2, Section 3.1).
- Label noise does not stop at interpolation: the iterates of label-noise SGD follow, on the slow time scale $\eta^2$, a sharpness flow $dY/ds = -\frac{\sigma^2}{4}\operatorname{grad}_{\Gamma_y}\Delta L$ on the interpolation manifold (Proposition 3, Section 3.2), whose Laplacian is twice an explicit function $J$ of the factors (Proposition 4), and minimizing $J$ over the interpolators is minimizing a data-weighted nuclear norm $\lVert S_L^{1/2} M S_R^{1/2} \rVert_\star$ whose unique minimizer is the target with high probability (Proposition 5). The sharpness flow itself converges to $M_\star$ from any full-row-rank start (Proposition 6; Proposition 28 in Appendix C).
- The separation uses the two-layer parameterization: label-noise SGD applied directly to the matrix $M$, with any step size, never gets closer than $\frac{1}{\sqrt{8}}\lVert M_0 - M_\star \rVert_{\mathrm{F}}$ to the target (Proposition 13, Appendix B.6).
- The paper presents this as the first proof of a strict benefit to generalization due to stochasticity for two-layer linear networks, complementing the separation proved for diagonal linear networks (Section 1).

## Limits

- The GD failure branch requires a sufficiently large initialization relative to the spectral shape of the factors; the noise branch holds for any fixed full-row-rank initialization. The theorem is about two algorithms in one exactly solvable model, not about a trained nonlinear network.
- The recovery guarantee for label-noise SGD is asymptotic in the step size: the sharpness-flow description holds as $\eta \to 0$ with the number of steps growing like $\eta^{-2}$, under regularity conditions verified in the paper's Appendix D.
- The depth effect (deeper linear networks recover better, Figures 2 and 5) and the effect of the noise magnitude (Figure 4) are empirical only; the paper states that quantifying the effect of depth is future work (Section 5).