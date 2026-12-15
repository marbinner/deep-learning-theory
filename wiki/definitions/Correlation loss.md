---
type: definition
kind: object
summary: The loss that is one minus the product of the label and the prediction.
axis: objective
source: "[[arnaboldi2024repetita]]"
locator: "Assumption 3"
review: draft
---

The **correlation loss** of a prediction $\hat y$ for a real label $y$ is

$$\ell(\hat y, y) = 1 - \hat y\, y .$$

Minimizing it increases the product of the prediction and the label without bound; the source uses it in Algorithm 1 with single-sample steps.

```quote
Algorithm 1 is run with single-sample steps ($n_{b}=1$), and uses the correlation loss

$$\mathcal{L}(y,\hat{y})=1-y\hat{y}.$$
```

> [!notation]
> - $\hat y$ — the network's prediction.

## Remarks

- The source writes the loss with the label first; the wiki normally writes the prediction first, so the formula is written $\ell(\hat y,y)$.
- Unlike the [[Squared loss]], the correlation loss is not bounded below after scaling the prediction, but the network's output scale is fixed by the norm of the weights and the fixed output layer.
