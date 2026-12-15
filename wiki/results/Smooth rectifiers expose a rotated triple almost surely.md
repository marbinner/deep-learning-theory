---
type: result
summary: "For a smooth rectifier on a rotated triple, Gaussian initial weights almost surely give a population saddle whose fastest directions are excited by a finite sample."
kind: theorem
rigor: proved
assumes: ["[[Candidate initializations for a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

For either activation in [[Candidate initializations for a rotated triple]], the largest eigenvalue of the [[A trainable bias exposes an odd target at second order|population Hessian]] $J$ satisfies $\eta\lambda_{\max}(J)<2$.

For the smooth activation and Gaussian start, almost surely in the initial weights there are exactly $m$ negative eigenvalues with multiplicity, and the start is [[A population saddle excited by sampling|a population saddle excited by sampling]]. This holds at every fixed finite width, even if the initial feature second moment matrix is singular.

For ReLU a sufficient condition for the same excitation is a positive definite feature second moment matrix and at least one nonzero label correlation with an activation derivative. The number of negative eigenvalues then equals the number of nonzero such correlations.

> [!notation]
> - $s$ — task sign.
> - $J$ — population risk Hessian at the start.

## Proof

Use the [[A trainable bias exposes an odd target at second order|block Hessian formula]]. Denote the scaled activation second moment by $F$ and the diagonal matrix of scaled label correlations with the activation derivatives by $D$. The nonzero blocks of $J$ lie in

$$\begin{pmatrix}F&-D\\-D&0\end{pmatrix}.$$

**Step size.** Let $c=(1+\chi)/2=2/\eta$. It suffices that $\lVert D\rVert^2<c(c-\operatorname{tr} F)$, with the operator norm. Indeed, completing the square in the bias block of $cI-J$ leaves $cI-F-D^2/c$ on the readout, then positive definite.

Symmetry and $\mathbb E[xx^\top]=I$ give $\operatorname{tr} F=\chi/2$ for ReLU and $\operatorname{tr} F=\chi/2+1/16$ for the smooth activation, by averaging the squared activation at opposite arguments. In both cases $\mathbb E y=0$ and $|\varphi'-1/2|\le1/2$ on the initial support. Thus $|D_{jj}|\le\beta/(2\sqrt m)$, already sufficient for ReLU.

For the smooth activation, $\varphi'(z)-1/2=z/\sqrt{1+4z^2}$. Hence $D_{jj}^2\le\mathbb E[z_j(x)^2]/m\le\chi$. Now

$$\lVert D\rVert^2\le\min(\chi,1/4)\le(1+\chi)/5<7(1+\chi)/32=c(c-\operatorname{tr} F).$$

**Correlations for the smooth activation.** Each $D_{jj}$ is real analytic in the corresponding weight vector since the law has finite support. It is nonconstant. Indeed in latent coordinates $u=A^\top w_j$ the derivative expansion at zero is $1/2+z-2z^3+O(z^5)$. The constant and linear terms have zero label correlation. Expanding the cube gives

$$\mathbb E[y z_j(x)^3]=\frac{6\beta s}{d^{3/2}}u_{i_1}u_{i_2}u_{i_3},$$

because the three target coordinates must each occur an odd number of times. This cubic polynomial is nonzero.

A nonconstant real analytic function on Euclidean space has level sets of Lebesgue measure zero. To see this, subtract the level. In one dimension zeros of a nonzero real analytic function are isolated. In higher dimension fix a last coordinate at which the slice is nonzero somewhere. By induction it is nonzero for almost every choice of the other coordinates. For each such choice the last-coordinate function is nonzero somewhere, so its zeros form a null set. Integrate on bounded boxes and exhaust the space. It follows from the Gaussian density and independence that all $D_{jj}^2$ are positive and pairwise distinct almost surely. The block formula gives exactly $m$ negative eigenvalues.

**Excitation without a rank assumption.** For an eigenvector of eigenvalue $-\mu<0$, the readout part $a$ is nonzero and the bias part is $Da/\mu$. The variance of the initial negative gradient of one example projected on the eigenvector is $a^\top F a$, since $y^2=1$ and the mean gradient vanishes. If it were zero, $Fa=0$ and the eigenvalue equation would imply $D^2a=\mu^2 a$. Distinct diagonal entries force $a$ to have just one nonzero coordinate, impossible since the smooth activation is positive and $F_{jj}>0$. In the ReLU case positive definiteness of $F$ gives positive variance directly for every negative eigenvector, and the rank of $D$ gives the stated count. ∎

> [!notation]
> - $F$, $D$ — second moment of the scaled activation vector and diagonal matrix of scaled label correlations with the initial activation derivatives.
> - $c$, $u$, $\mu$, $a$ — curvature cutoff, incoming weight in latent coordinates, negative curvature magnitude and readout part of an eigenvector.
> - $z_j(x)$ — scaled input to unit $j$ before adding the bias.

## Remarks

Almost sure excitation does not give a positive lower bound on the curvature uniform in the random weights. A small nonzero correlation can still give very slow growth.
