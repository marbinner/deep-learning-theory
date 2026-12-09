---
type: result
summary: For an under-parameterized model with a strongly convex loss and a locally constant rank, a large enough output scale makes the lazy gradient flow converge geometrically to a local minimum of the objective, which need not be global.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Theorem 2.5"
assumes: ["[[Large output scale]]", "[[Gradient flow (definition)]]", "[[Squared loss]]"]
review: draft
---

Suppose the space in which the model outputs is separable, the loss $\Phi$ is strongly convex, $h(\theta_0) = 0$ and the rank of $\mathrm{J}h(\theta)$ is constant on a neighbourhood of the initialization $\theta_0$. Then there is an $\alpha_0 > 0$ such that for every $\alpha \ge \alpha_0$ the [[Gradient flow (definition)|gradient flow]] of

$$G_\alpha(\theta) = \frac{1}{\alpha^2} \Phi(\alpha h(\theta))$$

converges at a geometric rate, asymptotically independent of $\alpha$, to a local minimum of $G_\alpha$.

The lazy flow of an under-parameterized model converges; because the image of $\mathrm{J}h(\theta_0)$ need not contain the global minimizer of $\Phi$, the limit is in general not a global minimum.

```quote
Theorem 2.5 (Under-parameterized lazy training). Assume that $\mathcal{F}$ is separable, $R$ is strongly convex, $h(w_{0})=0$ and $\rank Dh(w)$ is constant on a neighborhood of $w_{0}$. Then there exists $\alpha_{0}>0$ such that for all $\alpha\geq\alpha_{0}$ the gradient flow (4) converges at a geometric rate (asymptotically independent of $\alpha$) to a local minimum of $F_{\alpha}$.
```

> [!notation]
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\Phi$ — the loss, a function of the output of the model; the source writes `R` for it.
> - $G_\alpha$ — the training objective of the scaled model; the source writes `F_\alpha` for it.

## Proof

In the source, Section 2.3 and Appendix B.5: the same comparison with the linearized flow as in [[Training a strongly convex loss in the lazy regime converges linearly]], performed on a straightened neighbourhood of the image of $h$.

## Remarks

- The source writes `\mathcal{F}` for the space of outputs and `\rank` for the rank; the rank condition holds generically, on an open dense set of parameters (Section 2.3).
- The source contrasts this with the global convergence results for the mean-field scaling of [[Mean-field limit]], which are not limited to lazy dynamics but assume an infinite number of parameters (Section 2.3).
