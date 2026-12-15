---
type: result
kind: theorem
rigor: proved
summary: In a four-unit network a larger sample delays the first small gain. A projection of the initial empirical gradient predicts the crossing update.
assumes: ["[[Four rectifiers on a noisy three-bit parity]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Train [[Four rectifiers on a noisy three-bit parity]]. Let $\hat u$ be the negative gradient in the four readout weights at initialization. Subtract its coordinate mean from each entry to give $\hat u_\perp$. Set

$$\kappa=\frac{\sqrt{61}-5}{96},\qquad \rho=1+4\kappa,\qquad
q=\frac{1}{1+(16\kappa)^{-2}}.$$

For each update $t$ forecast the [[Fraction of predictable squared loss recovered|fraction of predictable loss recovered]] by

$$\hat G_t=\frac{\rho^{2t}q\lVert\hat u_\perp\rVert^2}{\kappa\beta^2}.$$

Let the level $s_n$ tend to zero with $n s_n\to\infty$. With probability tending to one, the first update with $\hat G_t\ge s_n$ is finite and equals the actual [[Time to a specified drop in population risk|first passage time]] $\tau(\beta^2 s_n/2)$. For $s_n=1/\sqrt n$ this time minus $\log n/(4\log\rho)$ stays bounded in probability. For any sufficiently small fixed positive level the corresponding leading time is $\log n/(2\log\rho)$.

A forecast using only the sample count can replace $q\lVert\hat u_\perp\rVert^2$ by its expectation $5q/(16n)$.

> [!notation]
> - $\hat u$, $\hat u_\perp$ — initial negative gradient in the readout and its part perpendicular to the all-ones vector.
> - $\kappa$, $\rho$, $q$ — magnitude of the most negative population eigenvalue, fastest growth factor per step and readout share of the squared norm of its eigenvectors.
> - $s_n$, $\hat G_t$ — specified fraction of available gain and forecast of that fraction at update $t$.

## Proof

At the four positive-product vertices a given unit is active only on its matching vertex, with preactivation $\sqrt3$. At the four negative-product vertices it is active on the three other than its opposite, with preactivation $1/\sqrt3$. Thus all preactivations are separated from zero. Orthogonality of the triple to the linear functions follows by averaging the remaining signs after multiplying by one coordinate.

In the [[A trainable bias exposes an odd target at second order|population Hessian]] this gives $D=-I/16$, since the scaled correlation for a unit is $\beta(1-3)/16$. The second moment $F$ has diagonal $(3+3/3)/32=1/8$. Two distinct units are active together at two negative-product vertices, giving off-diagonal $2/(3\cdot32)=1/48$. Hence the eigenvalues of $F$ are $3/16$ on the constant direction and $5/48$ on its three-dimensional orthogonal complement.

On a direction with second moment $v$, the readout and bias block of the Hessian is

$$\begin{pmatrix}v&1/16\\1/16&0\end{pmatrix}.$$

Its negative eigenvalue has magnitude $(\sqrt{v^2+1/64}-v)/2$, strictly decreasing in $v$. Its largest positive eigenvalue across both blocks is $(3+\sqrt{13})/32<1/2$, so the step size satisfies the stability restriction. The fastest growth comes from the three contrasts with $v=5/48$. At eigenvalue $-\kappa$ the bias coordinate is $-1/(16\kappa)$ times the readout coordinate. The initial negative empirical gradient vanishes outside the readout, so its squared projection onto this eigenspace is $q\lVert\hat u_\perp\rVert^2$.

Since $y^2=1$ and the population readout gradient is zero, $\operatorname{Cov}(\hat u)=F/n$. The expected squared projection is $3q(5/48)/n>0$. The available population risk reduction over zero is $\beta^2/2$. Applying [[How the initial empirical gradient sets the time to a drop in population risk]] at level $\beta^2 s_n/2$ gives the stated forecast and crossing times. ∎

> [!notation]
> - $v$ — eigenvalue of the second moment matrix of the scaled activations.

## Remarks

The exact population update from the same initialization never moves. The empirical fluctuations start the dynamics here. The logarithmic delay concerns a fixed initialization and a fixed input dimension. It need not hold for nonzero initial biases or for gradients evaluated on fresh data at each step.
