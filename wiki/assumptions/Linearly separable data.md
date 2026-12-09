---
type: assumption
summary: Some weight vector gives every training example a positive margin, so a linear predictor can classify the data without an error.
axis: [data, target]
source: "[[soudry2018implicit]]"
locator: "Assumption 1"
review: draft
---

The training data $(x_i, y_i)$ has labels $y_i \in \{-1, 1\}$ and is **linearly separable**: there is a weight vector $w_\star$ such that

$$y_i w_\star^\top x_i > 0 \quad \text{for every } i .$$

> [!notation]
> - $w_\star$ — a weight vector that separates the data.

## Remarks

- The source assumes without loss of generality that every label is positive, replacing $x_i$ by $y_i x_i$. The definition above keeps the labels and the sign in the margin.
- Separability rules out the case in which no linear predictor can classify the data. The loss can then be driven to zero only by letting the norm of the weight vector diverge.
