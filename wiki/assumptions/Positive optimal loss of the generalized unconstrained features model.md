---
type: assumption
summary: The generalized unconstrained features model associated with the architecture, loss, data and equivalence relation has positive optimal loss.
axis: [data, target]
source: "[[sukenik2025neural]]"
locator: "Theorem 4.3 and Theorem 4.6"
review: draft
---

Let $\mathcal{L}_{\mathrm{GUFM}}^\star$ be the optimal loss of the generalized unconstrained features model associated with the architecture, the loss, the data and the equivalence relation on the training examples (the source's optimization problem (8)). Then

$$\mathcal{L}_{\mathrm{GUFM}}^\star > 0 .$$

```quote
#### Theorem 4.3 .

Let the architecture be $L$-RN1 or $L$-Tx1 for x $\in\{1,2\}$. Assume the inner dimension of the $L$-Tx1 is at least $2V+2$ and the inner dimension of $L$-RN1 is at least 4. Consider the optimization problem (7) with $\lambda$ independent of the number of layers. Consider also its corresponding GUFM (8) with the same loss $\mathcal{L}$ and the equivalence relation defined by pairs of samples in $X$ that coincide (for transformers, these correspond to a pair of identical contexts). If $\mathcal{L}^{*}_{\text{GUFM}}>0,$ then
```

> [!notation]
> - $\mathcal{L}_{\mathrm{GUFM}}^\star$ — the optimal loss of the generalized unconstrained features model.

## Remarks

- The source writes the optimal GUFM loss as `\mathcal{L}^{*}_{\text{GUFM}}`; this note writes it $\mathcal{L}_{\mathrm{GUFM}}^\star$.
- Theorem 4.6 of [[sukenik2025neural]] imposes the same condition on the corresponding GUFM with regularization $\lambda_L$.
