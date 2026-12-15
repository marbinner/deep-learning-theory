---
type: result
summary: "On three-bit parity a first-order cancellation makes the initial gradient one order smaller and changes the leading time to the first shrinking gain by a factor of three."
kind: theorem
rigor: proved
assumes: ["[[Bias interventions on the four parity rectifiers]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Take the [[Bias interventions on the four parity rectifiers|first-order cancellation]] $b=16\hat u$. Define

$$v=(I+16\hat D)\hat u,\qquad
\kappa=\frac{\sqrt{61}-5}{96},\qquad \rho=1+4\kappa,\qquad
q=\frac{1}{1+(16\kappa)^{-2}}.$$

Write $v_\perp$ for $v$ with the mean of its entries subtracted. For $s_n\to0$ with $n s_n\to\infty$, the first update to recover [[Fraction of predictable squared loss recovered|fraction]] $s_n$ equals, with probability tending to one, the first positive integer $t$ with

$$\frac{\rho^{2t}q\lVert v_\perp\rVert^2}{\kappa\beta^2}\ge s_n.$$

At $s_n=1/\sqrt n$, the [[Time to a specified drop in population risk|first passage time]] differs from $3\log n/(4\log\rho)$ by a term bounded in probability. This leading time is three times the one for [[Initial biases select which directions grow at a population saddle|zero initial biases]]. With the [[Biases can make the empirical gradient exactly zero without changing the initial predictions|exact empirical cancellation]] instead, the first passage time is infinite with probability tending to one in exact arithmetic.

> [!notation]
> - $v$, $v_\perp$ — residual readout force assuming unchanged activation signs and its contrast component.
> - $\kappa$, $\rho$, $q$ — fastest curvature magnitude, growth factor and readout share of squared norm.
> - $s_n$ — required fraction of available gain.

## Proof

By the [[Finite samples start feature learning at a population saddle|population calculation]], the means of $\hat u$ and $\hat D$ are zero and $-I/16$, respectively. The change of bias is $O_{\mathbb P}(n^{-1/2})$. With probability tending to one all gates retain their signs, and the new negative sample gradient has just its readout part $v$. It is $O_{\mathbb P}(1/n)$.

**The second-order perturbation reaches the fast directions.** By the multivariate central limit theorem the pair $(\sqrt n\hat u,\sqrt n(\hat D+I/16))$ converges to a centered Gaussian on the linear span of the centered one-example vectors. This is the support because a linear functional has zero variance exactly when it vanishes on all these centered vectors of positive probability. The scaled contrast $n v_\perp$ is a homogeneous quadratic polynomial of the pair, given by multiplying the diagonal matrix by the vector, multiplying by 16 and subtracting the mean entry.

This polynomial is nonzero somewhere on that span. Use one example at the vertex with three positive signs and with positive label. Only the matching unit is active. Its readout force is $\sqrt3/2$ and its centered diagonal entry is $1/2+1/16$. All other readout forces are zero. Thus subtracting the mean leaves a nonzero vector. The squared norm of the polynomial is nonconstant, since it vanishes at the origin. On a linear space a nonconstant polynomial of a nondegenerate Gaussian has no atoms. Indeed, for each fixed value subtract it and condition on all but one coordinate in orthonormal coordinates on the space. A nonzero coefficient polynomial vanishes only on a null set by induction on dimension, and elsewhere the resulting nonzero univariate polynomial has only finitely many roots. The Gaussian has a density on that space.

It follows that $n\lVert v_\perp\rVert$ converges in distribution to an atomless variable positive almost surely. Projection onto the fastest growing space multiplies this norm by $\sqrt q$. Apply [[Time to a risk drop from a perturbed saddle with a weaker growing direction]] with the fastest factor $\rho$, force scale $1/n$ and risk drop $\beta^2 s_n/2$. At $s_n=1/\sqrt n$ the ratio of the required gain to the squared force is $n^{3/2}$ times a factor bounded in probability with reciprocal bounded in probability. Taking logarithms gives the time claimed.

Finally, all four population diagonal entries are nonzero and the original activation signs are strict, so the exact cancellation exists with probability tending to one. At that start the gradient vanishes. ∎

## Remarks

The factor three concerns a particular shrinking level. Other levels change the factor. A correction of order $1/n$ to the first-order biases can matter, since the residual forcing itself is of that order.
