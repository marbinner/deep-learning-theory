---
type: assumption
summary: "At every step each example of the batch is transformed, together with its label, by its own element of a compact group, drawn uniformly and independently of the weights."
axis: data
source: "[[nordenfors2024ensembles]]"
locator: "Section 4.2, Eq. (8)"
review: draft
---

A compact group $G$ acts on the inputs by $\varrho_0(g)$ and on the labels by $\varrho_L(g)$. At every step a batch of $B$ examples is drawn uniformly from the training sample, together with $B$ independent elements $g_1,\dots,g_B$ from the uniform (Haar) distribution on $G$. The gradient is taken on the transformed examples $\bigl(\varrho_0(g_k)x_k,\,\varrho_L(g_k)y_k\bigr)$. The draws are independent from one step to the next, and of the weights.

```quote
At each step, we uniformly draw a batch $B_{t}\subseteq D$ of $s$ data-examples from the training set $D$ together with $s$ i.i.d Haar-distributed group elements $g_{k}$. We apply $(\rho_{0}\oplus\rho_{N})(g_{k})$ to $(x_{k},y_{k})$, for every $k\in\{1,\ldots,s\}$, then calculate the average gradient of the estimated risk over the batch.
```

> [!notation]
> - $G$ — the compact group.
> - $g_k$ — the group element drawn for example $k$ of the batch.
> - $\varrho_0(g)$ — the linear map by which $g$ acts on an input.
> - $\varrho_L(g)$ — the linear map by which $g$ acts on a label.

## Remarks

- The average of the batch gradient over the draws is the gradient of the group-averaged loss of [[Augmentation averaged over a compact group]]. One batch gives that gradient plus noise.
- Independence of the weights holds for batches drawn with replacement. Passes through a shuffled sample do not meet it (Remark 6 of the source).
- The transformations are drawn from the whole group. An augmentation that favours some elements, such as rotations by small angles, does not meet the condition.
