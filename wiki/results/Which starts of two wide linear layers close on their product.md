---
type: result
summary: "For a two-layer linear network wider than its input and output, with factors of full row rank, the end-to-end matrix has an equation of its own for every loss in exactly two families of starts."
rigor: proved
kind: theorem
provenance: published
source: "[[tao2026when]]"
locator: "Theorem 3.1; proof in Appendix B.9"
assumes: ["[[Deep linear network (definition)]]", "[[Two-layer linear network wider than its input and its output]]", "[[Both factors of a two-layer linear network start at full rank]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Intrinsic dynamic property]]", "[[Neuron covariance of a two-layer linear network]]"]
shows: ["[[Intrinsic dynamic property]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ and width [[Two-layer linear network wider than its input and its output|$m > \max(c,d)$]] whose [[Both factors of a two-layer linear network start at full rank|two factors start at full rank]] $c$ and $d$, trained by [[gradient flow (definition)|gradient flow]] on a loss of its [[Loss of a linear network that is a differentiable function of its end-to-end matrix|end-to-end matrix]] $Z$. Let $\Gamma_0$ be the initial [[neuron covariance of a two-layer linear network|neuron covariance]] and $J = \operatorname{diag}(I_c, -I_d)$. The start has the [[intrinsic dynamic property]] with respect to $Z$ if and only if one of the following holds:

1. $\operatorname{rank} \Gamma_0 = \max(c,d)$ and $\Gamma_0 J \Gamma_0 = \nu \, \Gamma_0$ for a real number $\nu$; or
2. $\operatorname{rank} \Gamma_0 = c + d$ and $J \Gamma_0$ has only two distinct eigenvalues, a positive one $a_+$ of multiplicity $c$ and a negative one $-a_-$ of multiplicity $d$.

In both cases the closed equation is

$$\frac{\mathrm{d}Z}{\mathrm{d}t} = - \bigl( \rho^2 I_c + Z Z^\top \bigr)^{1/2} \nabla\mathcal{J}(Z) - \nabla\mathcal{J}(Z) \bigl( \rho^2 I_d + Z^\top Z \bigr)^{1/2} ,$$

with $\rho = \lvert \nu \rvert / 2$ in the first and $\rho = (a_+ + a_-)/2$ in the second.

```quote
Assume $n,m\geq 1$, $r>\max(n,m)$, and $\rank U_{0}=n$, $\rank V_{0}=m$. Set $L_{0}=\max(n,m)$, $s=\rank F_{0}$, and $C_{0}=F_{0}F_{0}^{\top}$. Properties (O) and (I), with the latter interpreted in the original width-$r$ parameter space, are equivalent to the union of the following disjoint cases: [...] There are no positive cases with $L_{0}<s<N$.
```

> [!notation]
> - $J$ — the signature matrix $\operatorname{diag}(I_c, -I_d)$.
> - $\nu$ — in the first case, the number with $\Gamma_0 J \Gamma_0 = \nu \Gamma_0$.
> - $a_+$ — in the second case, the positive eigenvalue of $J\Gamma_0$.
> - $a_-$ — in the second case, the absolute value of the negative eigenvalue of $J\Gamma_0$.
> - $\rho$ — the number that stands in the closed equation, fixed by the start.
> - $\mathcal{J}$ — the loss as a function of the end-to-end matrix, twice continuously differentiable.

## Proof

Appendix B.9 of the source. The flows of all losses of $Z$ move $\Gamma$ within its orbit under the group of the matrices that preserve $J$. If $Z$ closes, this orbit has at most $cd$ dimensions, the number of entries of $Z$. Counting the dimensions of the orbits leaves the two families, and in both of them the closed equation can be written down.

## Remarks

- In the first case the network behaves like one of width $\max(c,d)$ that starts relaxed balanced with full rank. The second case has no counterpart below the width $c+d$.
- The author points out that the two families give no new motion of $Z$: a network of width $\min(c,d)$ with a scalar imbalance follows the same equation (its Proposition 3.10).
- The property is asked for all losses, for the whole matrix that turns gradients into velocities, and up to the first exit from a neighbourhood of the start. The theorem says nothing about closure up to a small error, or about training on one loss (its Remark 3.12 and Section 8).
- The source is a preprint by one author, who states that the arguments were developed with AI assistance and that the checks made "do not constitute verification by human experts" (its Section 8).
