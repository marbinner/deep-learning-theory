---
type: result
summary: "For a homogeneous network trained by gradient flow on the importance tempering loss below loss 1/n, every limit point of the normalized parameters is a KKT point of the minimum-norm separation problem with per-group margins 1/f[g_i]."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2022importance]]"
locator: "Theorem 1"
assumes: ["[[Homogeneous model trained by gradient flow below the loss threshold]]", "[[Importance tempering]]", "[[Groups given by label and spurious attribute]]"]
independent-of: [initialization]
about: ["[[Minimum-norm interpolation]]"]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Let the network be homogeneous of order $L$ (Assumption 1 of the source), let $\theta(t)$ follow [[gradient flow (definition)|gradient flow]] on the [[Importance tempering]] loss, and suppose the loss falls below $1/n$ at some time $t_0$. Then every limit point of $\theta(t_0)/\lVert \theta(t_0) \rVert$ is a scalar multiple of a KKT point of the minimum-norm separation problem with per-group margins,

$$\min_{\theta} \lVert \theta \rVert \quad \text{subject to} \quad y_i\, q(x_i, \theta) \ge 1/\vartheta_{g_i}, \quad i = 1, \dots, n,$$

so training with importance tempering reaches the [[minimum-norm least squares estimator|minimum-norm]] separator in which each group $g$ is separated by a margin of $1/\vartheta_{g_i}$ in units of the output — the group's temperature sets its margin ([[lu2022importance]], Theorem 1). With every $\vartheta_{g_i} = 1$ this is the untempered minimum-norm problem — the hard-margin SVM of the exponential loss — and the tempering is what makes it the cost-sensitive SVM the source names (its Section 2.2); the tempering changes which margins the implicit bias enforces, not the form of the bias.

> [!notation]
> - $q$ — the output of the network on an input, the source's letter, as declared in [[Importance tempering]].

```quote
For a homogeneous model $q(x,\theta)$ with some regularity conditions, let $\theta(t)$ denote the model parameters trained with gradient flow at time $t$. If there exists a time $t_{0}$ such that $\mathcal{L}^{\text{IT}}(\theta(t_{0}))<\frac{1}{n}$, then any limit point of $\frac{\theta(t_{0})}{\|\theta(t_{0})\|}$ is along the direction of (i.e., a scalar multiple of) a Karush-Kuhn-Tucker (KKT) point of the following minimum-norm separation problem: $$\min_{\theta}\|\theta\|\>\text{ s.t. }\>y_{i}q(x_{i},\theta)\geq 1/f[g_{i}],\hskip 7.22743pti=1,\ldots,n.$$
```

## Proof

The source proves it in its Appendix A by the dual approach of its reference [22] (Lyu and Li, "Gradient descent maximizes the margin of homogeneous neural networks"): the gradient flow of a homogeneous network under the exponential loss converges in direction to a KKT point of the minimum-norm problem whose constraints are the margins of the loss, and the per-group temperatures rescale each margin.

## Remarks

- The statement is the implicit-bias analogue of what [[Empirical risk minimization|ERM]] reaches with the untempered loss: the norm diverges and the direction converges, as on [[Implicit bias of homogeneous networks]]; the temperatures decide the margins the direction separates the groups by.
- The theorem says nothing about which temperatures are good: it holds for every choice of $f$, and the bound of [[Importance tempering with square-root-of-group-size temperatures minimizes the worst-group bound]] and the geometry of [[Importance tempering extricates minority collapse when the temperature goes on the classifier]] say where to put them.
- The regularity conditions of the source's Theorem 1 are the ones of its Assumption 1 plus the conditions of its Appendix A; the wiki's condition note states them as homogeneity, gradient flow and the loss below $1/n$.