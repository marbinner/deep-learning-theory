---
type: definition
kind: procedure
summary: For linearly separable data and a linear predictor, the weight vector of smallest Euclidean norm that gives every training example a margin of at least one.
axis: algorithm
source: "[[soudry2018implicit]]"
locator: "Eq. (4)"
review: draft
---

For [[linearly separable data]] $(x_i, y_i)$ with $y_i \in \{-1, 1\}$, the **maximum-margin classifier** is the weight vector

$$\hat w = \arg\min_{w} \lVert w \rVert^2 \quad \text{such that} \quad y_i w^\top x_i \ge 1 \text{ for every } i .$$

It is the solution of the hard-margin support vector machine for a linear predictor without a bias term.

> [!notation]
> - $\hat w$ — the maximum-margin weight vector.

## Remarks

- Only the direction of $\hat w$ matters for classification; the constraint fixes its scale.
- The definition uses the Euclidean norm. Maximizing the margin in another norm gives a different classifier, which is why the result for gradient descent is specific to this norm.
