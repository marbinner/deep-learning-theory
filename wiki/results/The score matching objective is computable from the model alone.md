---
type: result
summary: Under smoothness and a vanishing boundary term, the score matching objective equals the expectation of the trace of the model score's Jacobian plus half its squared norm, up to a constant.
rigor: proved
kind: theorem
provenance: published
source: "[[song2020sliced]]"
locator: "Section 2.1, Eqs. (2)–(3)"
assumes: ["[[Smooth data density with a finite score moment]]", "[[Differentiable model score with a decaying boundary term]]", "[[Score matching objective]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Score matching]]"]
uses: ["[[Score matching objective]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\rho$ be the density of the data and $r_\theta$ the score of the model, and suppose the data density and the model score satisfy [[Smooth data density with a finite score moment]] and [[Differentiable model score with a decaying boundary term]]. Then for every parameter value $\theta$ the [[score matching objective]] equals

$$J(\theta) = J_{\mathrm{c}}(\theta) + C, \qquad J_{\mathrm{c}}(\theta) := \mathbb{E}_{x\sim\mathcal{D}}\left[\operatorname{tr}\nabla_x r_\theta(x) + \frac{1}{2}\lVert r_\theta(x)\rVert^2\right],$$

where $C$ is a constant that does not depend on $\theta$.

```quote
By applying integration by parts, Hyvärinen (2005) shows that $L({\boldsymbol{\theta}})$ can be written as $L({\boldsymbol{\theta}})=J({\boldsymbol{\theta}})+\mathrm{C}$ (cf., Theorem 1 in Hyvärinen (2005)), where

$$J({\boldsymbol{\theta}})\triangleq\mathbb{E}_{p_{d}}\bigg[\operatorname{tr}(\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}}))+\frac{1}{2}\left\lVert\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})\right\rVert_{2}^{2}\bigg],$$

(2)

$\mathrm{C}$ is a constant that does not depend on ${\boldsymbol{\theta}}$, $\operatorname{tr}(\cdot)$ denotes the trace of a matrix, and

$$\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})=\nabla_{\mathbf{x}}^{2}\log\tilde{p}_{m}(\mathbf{x};{\boldsymbol{\theta}})$$

(3)

is the Hessian of the log-density function.
```

> [!notation]
> - $J_{\mathrm{c}}(\theta)$ — the computable part of the score matching objective: the expectation of the trace of the Jacobian of the model score plus half its squared norm.
> - $C$ — the constant that the equality adds, which does not depend on the parameters.

## Proof

The identity is Theorem 1 of Hyvärinen (2005), which the source states and cites. The source itself proves no more than this for the standard objective: it proves the identity for the sliced objective in Appendix B.2, by the same integration by parts, and says that the assumptions of the two theorems are the same apart from the conditions on the projection vectors (Section 3.1, after Theorem 1). Expanding the square in the definition of $J$ leaves a term that does not depend on $\theta$ and a cross term between the data score and the model score. The cross term is integrated by parts, and its boundary term vanishes by [[Differentiable model score with a decaying boundary term]]; what remains is the expectation of the trace of the Jacobian of $r_\theta$ and of half its squared norm.

## Remarks

- The source writes `L(θ)` for the objective and `J(θ)` for the computable expectation, which is Eq. (2) of the paper. This note writes $J(\theta)$ for the objective, as elsewhere in the wiki, and $J_{\mathrm{c}}(\theta)$ for that expectation.
- The source's `s_m` is this note's $r_\theta$, and its `∇_x s_m` is the Jacobian of the model score, whose trace is the sum of its diagonal entries.
- The source states the identity for the standard objective as Theorem 1 of Hyvärinen (2005) and proves nothing further for it here; the rigorous proof it gives, with the conditions of Appendix B.2, is for the sliced objective, [[The sliced score matching objective equals the projected Fisher divergence]]. The two share the conditions this note assumes.
- The result is an identity, not an approximation, and it involves no sample. Replacing the expectation by the average over a sample gives the objective that [[Score matching estimator]] minimizes.
- The trace is a sum of $d$ derivatives of the model score, one for each input coordinate. The source replaces it by a random projection to avoid computing all of them, which is the [[Sliced score matching objective]].
- The theorem determines the objective up to a constant, so the parameter value that minimizes it is the same as the one that minimizes the right-hand side. It says nothing about whether that minimizer can be found.