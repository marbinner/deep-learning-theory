---
type: result
summary: "For a symmetric positive semidefinite target and whitened inputs, identity-initialized deep linear networks converge at the largest step size allowed by the depth and target singular value bound."
rigor: proved
kind: theorem
provenance: published
source: "[[nar2018step]]"
locator: "Theorem 2 and Remark 4"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Symmetric positive semidefinite target matrix of a deep linear network]]", "[[Identity initialization of a deep linear network]]"]
independent-of: ["regime"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $T\in\mathbb{R}^{d\times d}$ be a symmetric positive semidefinite matrix and let $n$ training inputs satisfy $\frac{1}{n}\sum_{i=1}^n x_i x_i^\top = I_d$ ([[Whitened inputs]]). A [[Deep linear network (definition)|deep linear network]] of depth $L$ estimates $T$ by minimizing the [[Squared loss|squared error]], using [[Gradient descent (definition)|gradient descent]] with step size $\eta$. If every weight matrix is initialized at the identity, $W_j[0]=I_d$ for all $j\in[L]$, and

$$\eta \le \min\left\{\frac{1}{L},\ \frac{1}{L\rho(T)^{2(L-1)/L}}\right\},$$

then each weight matrix converges to $T^{1/L}$ at a linear rate. Here $\rho(T)$ is the largest singular value of $T$. The source notes that identity initialization of a deep linear network is equivalent to zero initialization of a linear residual network, and that the bound is almost tight for this target.

> [!notation]
> - $T$ — the symmetric positive semidefinite target matrix of the linear map to be learned.
> - $\rho(T)$ — the largest singular value of $T$.

```quote
#### Theorem 2 .
Assume that $R\in\mathbb{R}^{n\times n}$ is a symmetric positive semidefinite matrix, and given a set of points $\{x_{i}\}_{i\in[N]}$ which satisfy ${1\over N}\sum_{i=1}^{N}x_{i}x_{i}^{\top}=I$, the matrix $R$ is estimated as a multiplication of the square matrices $\{W_{j}\}_{j\in[L]}$ by minimizing
$${1\over 2N}\sum_{i=1}^{N}{\left\|Rx_{i}-W_{L}\dots W_{1}x_{i}\right\|}_{2}^{2}.$$
If the weight parameters are initialized as $W_{i}[0]=I$ for all $i\in[L]$ and the step size satisfies
$$\delta\leq\min\left\{{1\over L},\ {1\over L\rho(R)^{2(L-1)/L}}\right\},$$
then each $W_{i}$ converges to $R^{1/L}$ with a linear rate.
```

## Proof

The source proves Theorem 2 in Appendix B by diagonalizing the matrices and reducing the dynamics to $n$ independent scalar systems, then applying its scalar convergence lemma (Lemma 3) to each mode. The source writes the step size as `δ` and states in Remark 4 that identity initialization on a deep linear network is equivalent to zero initialization of a linear residual network.

## Remarks

- The result is about deep linear networks with identity initialization (which the source notes is equivalent to zero initialization of linear residual networks), squared error, whitened inputs and a symmetric positive semidefinite target; it does not give a maximum recoverable step size for a finite nonlinear residual network or compare its step size to the initial Hessian threshold.
- The source derives the corresponding necessary upper bound in Corollary 1; see [[The step size for convergence of a deep linear network is bounded by depth and target singular value]].
- The source says that the bound is almost tight: with identity initialization the algorithm converges at step sizes close to the upper bound of Corollary 1, whereas other global optima are unstable there.
