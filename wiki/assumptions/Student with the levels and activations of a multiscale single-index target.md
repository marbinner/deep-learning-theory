---
type: assumption
summary: The network that is trained has the form of the multiscale single-index target, with the same number of levels, patch size and activations, so that only the filters are unknown.
axis: architecture
source: "[[bruna2026multiscale]]"
locator: "Section 6"
models: ["[[Multiscale single-index model]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The network that is trained computes the same recursion as the target of a [[Multiscale single-index model (definition)|multiscale single-index model]]: the same number of levels $L$, the same patch size $s$ and the same activations. Its parameters are its own filters, one unit vector $w^{(l)} \in \mathbb{R}^s$ for each level, which is $w^{(l)}_t$ after $t$ steps of training. The **overlap** of level $l$ is the correlation of the student's filter with the planted one,

$$\rho_l = u^{(l)\top} w^{(l)} \in [-1, 1] .$$

> [!notation]
> - $\rho_l$ — the overlap of level $l$: the inner product of the student's filter with the planted filter of that level. $\rho_{l,t}$ is the overlap after $t$ steps.

```quote
In our context, such canonical method naturally brings us to an online SGD method, this time trained on a teacher-student setting. In other words, given respectively teacher $\theta=(\theta_{1},\ldots,\theta_{K})$ and student $\tilde{\theta}=(\tilde{\theta}_{1},\ldots,\tilde{\theta}_{K})$ parameters, one could consider online SGD over either the population correlation loss [...]
```

## Remarks

- The student is a convolutional network with one filter per layer. It knows how the input is cut into patches, how many levels there are, and what the activations are. What is left to learn is $L$ unit vectors in $\mathbb{R}^s$.
- The source writes the overlap of level `j` as `m_j`. [[dai2026multiscale]] write the two overlaps of their model as `ρ_t` for the first level and `χ_t` for the second.
