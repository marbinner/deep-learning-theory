---
type: result
summary: "The fastest initial curvature is bracketed by maxima of one-unit scores, giving finite-width distribution bounds and a vanishing error for the rescaled curvature."
kind: theorem
rigor: proved
assumes: ["[[Gaussian prefixes and matched hidden updates on a rotated triple]]", "[[Separate learning rates for the hidden layer and readout on a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[Gaussian prefixes and matched hidden updates on a rotated triple]] with either step choice. Thus the ratio $\gamma=\eta_1/(m\eta)$ is fixed in the matched case and is $1/m$ with equal steps. In the rescaled coordinates of [[When widening speeds up the first fall in population risk]] let $\kappa_m$ be the magnitude of the most negative initial population curvature.

For each initial hidden weight write $z_j(x)=w_j(0)^\top x/\sqrt d$ and set

$$c_j=\mathbb E[y\varphi'(z_j(x))],\qquad
\nu_j=\mathbb E[\varphi(z_j(x))^2],\qquad
U_j=\sqrt{\gamma}\,|c_j|,\qquad
\omega_j=\sqrt{U_j^2+\left(\frac{\nu_j}{2m}\right)^2}-\frac{\nu_j}{2m}.$$

At each width,

$$\max_j \omega_j\le\kappa_m\le\max_j U_j.$$

Thus, for any real cutoff $q$, with probabilities over initial weights for a fixed task,

$$\mathbb P\{U_1\le q\}^m
\le\mathbb P\{\kappa_m\le q\}
\le\mathbb P\{\omega_1\le q\}^m.$$

In particular at fixed input dimension,

$$0\le\max_j |c_j|-\frac{\kappa_m}{\sqrt\gamma}
\le\frac{\max_j \nu_j}{2m\sqrt\gamma}
=O\left(\frac{\log m}{m\sqrt\gamma}\right)\quad\text{almost surely as }m\to\infty.$$

> [!notation]
> - $z_j(x)$ — scaled input to unit $j$ before adding its bias.
> - $\kappa_m$, $c_j$, $\nu_j$ — magnitude of leading negative curvature, label correlation with an activation derivative and second moment of an unscaled activation.
> - $U_j$, $\omega_j$, $q$ — upper and lower statistics from one unit and a test cutoff.

## Proof

In the [[When widening speeds up the first fall in population risk|matrix for the negative of the rescaled Hessian]], deleting the negative semidefinite readout block can only increase the largest eigenvalue. This leaves a direct sum of two-dimensional blocks with off-diagonal entries $\sqrt{\gamma}\,c_j$ and zero diagonal, plus zeros. Its largest eigenvalue is $\max_j U_j$.

Conversely restrict the full quadratic form to just the readout and bias of unit $j$. The corresponding block has the same off-diagonal entry but first diagonal entry $-\nu_j/m$. Its largest eigenvalue is $\omega_j$. Maximizing gives the lower bound. Each sequence of individual statistics at fixed width is independent and identically distributed across units, which gives the probability bounds.

The error estimate follows from $\omega_j\ge U_j-\nu_j/(2m)$. On the rotated cube the inputs have identity second moment. Pairing each vertex with its negative gives

$$\nu_j=\frac{\lVert w_j(0)\rVert^2}{2d}+\frac1{16}.$$

The Gaussian integral gives $\mathbb E[\exp(\lVert w_j(0)\rVert^2/4)]=2^{d/2}$. Thus the probability that the largest squared norm among the first $m$ exceeds $12\log m$ is at most $2^{d/2}/m^2$. Summability implies this happens only finitely often almost surely. ∎

## Remarks

The distribution bounds need only a one-unit calculation. They do not require that the fastest growing direction use just one unit. A linear combination can reduce the readout penalty. [[The distribution of the initial growth rate at large width on a rotated triple]] uses the error bound on a smaller scale than the distance from the limiting rate.
