---
type: result
summary: "Two sequences of quadratic losses can have the same Hessian distribution at every step and opposite mean square behavior. The boundary depends on the mean squared cosine of the angle between successive axes."
rigor: proved
kind: proposition
assumes: ["[[Quadratic losses with randomly rotating axes]]", "[[A strongly convex quadratic objective]]", "[[Interpolating minimum (definition)]]"]
independent-of: [target, architecture, initialization, regime]
models: ["[[Quadratic models of training]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Linear stability of minima under SGD]]", "[[Stochastic stability during training]]"]
review: draft
---

How far does the steep direction have to turn between two updates to offset an unstable step along it?

Use [[Quadratic losses with randomly rotating axes|randomly rotating axes]] and a fixed step size $\eta$ in two dimensions. Write $A=(1-\eta\alpha)^2$ and $D=(1-\eta\delta)^2$ for the squared multipliers along the two axes. Assume $A>1$, $0<D<1$ and $AD<1$. Put $c=\mathbb{E}[\cos^2\omega]$ for the turn from one step to the next.

The condition for $\mathbb{E}\lVert\theta_t\rVert^2$ to tend to zero from every deterministic start and every initial orientation is

$$c<c_\star=\frac{1-AD}{A+D-2AD}.$$

At equality the second moment stays bounded and need not decay. Above the boundary it grows exponentially for a uniform initial orientation independent of any fixed nonzero starting point.

For example, take $\eta=1$, $\alpha=3$, $\delta=3/4$. Then $A=4$, $D=1/16$ and $c_\star=4/19$. Start the axes at a uniform random angle. Turning by a random sign times $3\pi/8$ at every step gives contraction. Turning by a random sign times $\pi/3$ gives growth. Both give the same uniform orientation at every individual step and the same mean Hessian $(15/8)I$.

> [!notation]
> - $A$ — squared multiplier on the steeper axis.
> - $D$ — squared multiplier on the other axis.
> - $c$ — mean squared cosine of the turn, with $c_\star$ its critical value.

```figure
id: rotating-axes-second-moment
title: How much alignment can the iteration tolerate?
about: The larger eigenvalue of the two-coordinate moment update controls growth. The steep axis multiplies squared length by four. Choose the multiplier on the other axis. At the default value the curve crosses one at 4/19. A right angle at every step is at the left edge.
x: mean squared cosine of the turn | 0 .. 1
y: growth factor per step | 0 .. 4.1
control: slow | other squared multiplier | 0.01, 0.0625, 0.125, 0.2 | 0.0625
series: second moment | (x*(4+slow)+sqrt(x^2*(4-slow)^2+16*slow*(1-x)^2))/2
rule: y = 1 | stability boundary
```

## Proof

Express the iterate in the current eigenbasis. A gradient step multiplies the coordinates by $1-\eta\alpha$ and $1-\eta\delta$. The change to the next eigenbasis then rotates by $-\omega$. In each squared coordinate the mixed term has zero conditional expectation because the turn is independent of the past and symmetric about zero.

Thus the column vector of the two expected squared coordinates is multiplied at each step by

$$M=\begin{pmatrix} cA & (1-c)D \\ (1-c)A & cD \end{pmatrix}.$$

The sum of the two moments is the expected squared norm. The eigenvalues of $M$ are real, with larger one

$$\rho=\tfrac12\left(c(A+D)+\sqrt{c^2(A-D)^2+4AD(1-c)^2}\right).$$

It dominates the other in absolute value since the trace is nonnegative. The smaller eigenvalue is at most $cD<1$. Consequently $\rho<1$ exactly when

$$\det(I-M)=1-AD-c(A+D-2AD)>0.$$

The coefficient $A+D-2AD$ is positive since it equals $1-AD+(A-1)(1-D)$. At the boundary the eigenvalues are distinct and the second has absolute value below one, since their product is $(2c-1)AD$. Hence the powers are bounded.

For $0<c<1$ the larger eigenvalue exceeds both diagonal entries. A left eigenvector for it has positive entries, for example $((1-c)A,\rho-cA)$. Its inner product with the vector of moments multiplies by $\rho$ at every step and bounds the sum above and below up to positive factors. This proves growth or nondecay when applicable. At $c=1$ a uniform initial angle puts half the initial squared norm on the expanding axis in expectation. At $c=0$ two updates multiply both moments by $AD<1$.

> [!notation]
> - $M$ — matrix updating the two expected squared coordinates.
> - $\rho$ — its larger eigenvalue.

## Remarks

This calculation holds for the specified sequence of correlated quadratics. It separates the role of consecutive directions from the [[Mean square stability of SGD at an interpolating minimum|threshold for freshly sampled minibatches]]. It does not assert that a growing second moment implies divergence on almost every trajectory.
