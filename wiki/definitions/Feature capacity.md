---
type: definition
kind: quantity
summary: The fraction of an embedding dimension that one feature occupies, measured by the squared length of its embedding vector relative to its overlaps with all features.
source: "[[scherlis2022polysemanticity]]"
locator: "Section 2.1, Equation (3)"
review: draft
---

For a [[Superposition (definition)|linear representation]] with embedding matrix $E \in \mathbb{R}^{m \times N}$, the **capacity** of feature $i$ is

$$C_i = \frac{(E_{\cdot,i} \cdot E_{\cdot,i})^2}{\sum_{j=1}^{N} (E_{\cdot,i} \cdot E_{\cdot,j})^2},$$

and $C_i = 0$ when $E_{\cdot,i} = 0$. The total capacity is the sum of the capacities of all features.

```quote
Let $W_{\cdot,i}\in\mathbb{R}^{d}$ be the embedding vector for feature $i$. The capacity allocated to feature i is

$\displaystyle C_{i}=\frac{(W_{\cdot,i}\cdot W_{\cdot,i})^{2}}{\sum_{j}(W_{\cdot,i}\cdot W_{\cdot,j})^{2}}$

[(3)]
[...] By this definition, $C_{i}$ is bounded between 0 and 1. In the case $W_{\cdot,i}=0$, where this expression is undefined, we set $C_{i}=0$.
```

> [!notation]
> - $C_i$ — the capacity of feature $i$: the fraction of an embedding dimension it occupies.

## Remarks

The paper reads $C_i$ as the fraction of a dimension allocated to feature $i$. It is also the squared correlation coefficient between $x_i$ and the $i$-th coordinate of $E^\top E x$, which the paper shows in Appendix E. Appendix G defines an alternative capacity that agrees with this one for the efficient matrices studied in the paper. The source writes `W` for the embedding matrix; this page writes $E$.
