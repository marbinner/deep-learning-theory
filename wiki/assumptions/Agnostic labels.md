---
type: assumption
summary: "No structural relation is assumed between the labels and the inputs; the best single neuron may have positive risk."
axis: target
source: "[[frei2020agnostic]]"
locator: "Section 1 and Section 3"
models: ["[[Learning a single neuron]]"]
review: draft
---

The joint distribution $\mathcal{D}$ of $(x, y)$ is arbitrary: no relation is assumed between $y$ and $x$, so the best-fitting single neuron can have a positive population risk $\mathsf{OPT}$. The realizable case $\mathsf{OPT} = 0$ is the special case in which the labels come from a single-neuron teacher.

```quote
In the agnostic PAC learning setting (Kearns et al., 1994), no structural assumption is made regarding the relationship of the input and the label, and so the best-fitting neuron could, in the worst case, have nontrivial population risk.
```

> [!notation]
> - $\mathsf{OPT}$ — the smallest population risk achievable by a single neuron in the model class.

## Remarks

- The source writes $\mathsf{OPT}$ for the optimal population risk; the same symbol is kept here.
- The condition is the absence of a relation between inputs and labels. A theorem that uses it may still restrict the distribution of the labels, for example by bounding their absolute value, as [[frei2020agnostic]] does in Theorem 3.3.
