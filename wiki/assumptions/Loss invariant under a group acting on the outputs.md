---
type: assumption
summary: The loss on one example does not change when a group element transforms the prediction and the label together.
axis: objective
source: "[[nordenfors2025optimization]]"
locator: "Section 3, Assumption 3"
review: draft
---

A group $G$ acts on predictions and labels by linear maps $\varrho_L(g)$. The loss on one example satisfies

$$\ell\bigl(\varrho_L(g)\hat y,\ \varrho_L(g)y\bigr)=\ell(\hat y,y)\qquad\text{for every } g\in G \text{ and all } \hat y,\,y .$$

```quote
The loss $\ell$ is invariant, i.e. $\ell(\rho_{Y}(g)y,\rho_{Y}(g)y^{\prime})=\ell(y,y^{\prime})$, $y,y^{\prime}\in Y$, $g\in G$. [...] The third assumption guarantees that the loss-landscape is ’unbiased’ towards group transformations, which is certainly required to train any model respecting the symmetry group.
```

> [!notation]
> - $G$ — the group that acts on the outputs.
> - $g$ — an element of $G$.
> - $\varrho_L(g)$ — the linear map by which $g$ acts on a prediction or a label.

## Remarks

- If the group leaves the labels alone, as in classification of rotated images, every loss meets the condition.
- The condition is on the outputs. [[Loss invariant under a group action on the parameters]] is a symmetry of the training loss in the weights, which is a different thing.
