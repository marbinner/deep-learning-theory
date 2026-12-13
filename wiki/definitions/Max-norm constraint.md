---
type: definition
kind: procedure
family: regularizer
summary: A constraint on a network's weights that bounds the norm of each unit's incoming weights separately, unit by unit, rather than the norm of all the weights jointly.
axis: objective
source: "[[neyshabur2015norm]]"
locator: "Section 3, Eq. (3) with $\\mathsf{q} = \\infty$; Section 4"
penalizes: "the $\\ell_{\\mathsf{p}}$ norm of the incoming weights of each unit, bounded separately for every unit"
stochastic: no
review: draft
---

**The max-norm constraint** bounds the norm of the incoming weights of each unit of a network separately, at a fixed level $c > 0$, instead of bounding the norm of all the weights of the network jointly. In a network of depth $L$ with weight matrices $W^{(l)}$, the weights entering unit $j$ of layer $l$ are the row $W^{(l)}_j$, and with $1 \le \mathsf{p} < \infty$ the constraint is

$$\lVert W^{(l)}_j \rVert_{\mathsf{p}}^{\,\mathsf{p}} \le c^{\,\mathsf{p}} \qquad \text{for every unit } j \text{ and every layer } l ,$$

with the $\ell_\infty$ norm replacing the sum by the largest absolute entry when $\mathsf{p} = \infty$. The source states it as the case $\mathsf{q} = \infty$ of the group-norm regularizer $\mu_{\mathsf{p},\mathsf{q}}$ of Eq. (3) of [[neyshabur2015norm]], which takes an $\ell_{\mathsf{p}}$ norm over the weights entering each unit and then an $\ell_{\mathsf{q}}$ norm over the units: with $\mathsf{q} = \infty$ the $\ell_{\mathsf{q}}$ norm over the units becomes the largest of the per-unit norms, so bounding it by $c$ bounds every unit's norm by $c$. The source states this per-unit case as the regularizer $\mu_{\mathsf{p},\infty}(w)$ for every $\mathsf{p}$, and reports that for a layered ReLU network the smallest per-unit norm over the weight settings that compute a function equals the path norm of that function, the sum over the paths from the inputs to the output of the products of the absolute values of the weights along the path, for every $\mathsf{p} \ge 1$ (Theorem 5 of [[neyshabur2015norm]]), and that the capacity of the constrained class is independent of the width only for $\mathsf{p} = 1$ ([[A group-norm bound controls the Rademacher complexity of a ReLU network class]]).

```quote
When $q=\infty$ the group regularizer (3) imposes a per-unit regularization, where we constrain the norm of the incoming weights of each unit separately [...] In this Section we will focus on the special case of $q=\infty$, i.e. when we constrain the norm of the incoming weights of each unit separately.
```

> [!notation]
> - $c$ — the bound that the constraint puts on the norm of each unit's incoming weights, the same for every unit and every layer.
> - $\mathsf{p}$, $\mathsf{q}$ — the exponents of the two norms of the group norm of the source: the norm over the weights entering a unit, and the norm over the units, of which $\mathsf{q} = \infty$ is the per-unit case. The source writes them as italic `p` and `q`; this note writes them upright, distinct from the wiki's $p$, the number of trainable parameters.
> - $\mu_{\mathsf{p},\mathsf{q}}$ — the group-norm regularizer of Eq. (3) of the source, as a function of the weights of a network: the $\ell_{\mathsf{q}}$ norm, over the units, of the $\ell_{\mathsf{p}}$ norms of the weights entering each unit.

## Remarks

- The name. The source calls the per-unit case "per-unit regularization" and names no "max-norm constraint". The name this page carries is the hub's, and the wiki also uses "max-norm" for a different constraint: the one on an adversarial perturbation, the largest absolute value of any entry ([[Fast gradient sign method]]).
- The constraint, or a penalty. The source states the case $\mathsf{q} = \infty$ as a regularizer, the per-unit $\ell_{\mathsf{p}}$ norm of the weights of the network, and studies the class of functions whose norm is at most a bound, not as a projection applied during training. The constraint above is that class stated as a constraint on the weights.
- The source writes the network as a graph with a scalar weight `w` on each edge and no bias vectors; a bias enters only as an aside, a special "bias" node with output $1$ or a fixed "bias coordinate" in the input (Section 2). This note writes the wiki's symbols, $W^{(l)}_j$ for the weights entering unit $j$ of layer $l$ — the row of the weight matrix, with no bias term — and $n$ for the number of examples where a count is needed; the source writes `m` examples, `D` the input dimension, `H` the width and `d` the depth.
- A ReLU network computes the same function after the weights of each unit are scaled, so the constraint is a constraint on a representation of the function: the source shows that the smallest per-unit norm over the representations of a function equals its path norm (Theorem 5 of [[neyshabur2015norm]]), and states its bounds for the smallest norm.
- With $\mathsf{p} = 1$ the constrained class has a capacity bound that does not depend on the width, and the source shows that for $\mathsf{p} > 1$ the width dependence is unavoidable (Theorem 3 of [[neyshabur2015norm]]).