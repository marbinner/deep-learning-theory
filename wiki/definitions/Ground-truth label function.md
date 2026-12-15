---
type: definition
kind: object
summary: The function that assigns to every input the label of the cluster center closest to it.
axis: [data, target]
source: "[[li2019gradient]]"
locator: "Definition 1.3"
review: draft
---

For a [[Clusterable inputs with separated class labels|clusterable dataset]] with cluster centers $\{c_\ell\}_{\ell=1}^K$, the **ground-truth label function** $x \mapsto \tilde y(x)$ assigns to an input the label of the closest cluster center:

$$\tilde y(x) = \text{label of } c_{\hat\ell}, \quad \text{where } \hat\ell = \arg\min_{1 \le \ell \le K} \lVert x - c_\ell \rVert.$$

Applied to the training inputs it returns their ground-truth labels, $\tilde y(x_i) = \tilde y_i$; it is the function a classifier trained on corrupted labels is asked to recover.

> [!notation]
> - $\tilde y$ — the ground-truth label function; $\tilde y_i$ — the ground-truth label of the $i$th training input.

```quote
We define the ground truth label function $\bm{x}\mapsto\widetilde{y}(\bm{x})$ as the function that maps a point $\bm{x}\in\mathbb{R}^{d}$ to a class label $\{\alpha_{1},\alpha_{2},\ldots,\alpha_{\bar{K}}\}$ by assigning to it the label corresponding to the closest cluster center. In mathematical terms
$\displaystyle\widetilde{y}(\bm{x})=\text{label of }\bm{c}_{\hat{\ell}}\quad\text{where}\quad\hat{\ell}=\underset{1\leq\ell\leq K}{\arg\min}\left\|\bm{x}-\bm{c}_{\ell}\right\|_{\ell_{2}}.$
In particular, when applied to the training data it yields the ground truth labels i.e. $\tilde{y}(\bm{x}_{i})=\tilde{y}_{i}$.
```

## Remarks

- The function is defined by the geometry of the clusters, not by the observed labels: it is the target that [[Early stopping predicts the true label near every cluster under constant corruption]] says early-stopped gradient descent recovers near the clusters despite the corruption.
- It is a rule that assigns a label to every point of the space, so its `axis` names both `data` and `target`.