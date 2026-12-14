---
type: assumption
summary: The factor of a square matrix factorization starts at a matrix of full rank, with no restriction on its scale.
axis: initialization
source: "[[gunasekar2018characterizing]]"
locator: "Section 4, eq. (18)"
review: draft
---

In the symmetric matrix factorization $W = UU^\top$ with $U \in \mathbb{R}^{d \times d}$, the factor starts at a matrix $U_0$ of full rank, whatever its scale:

$$U_0 \in \mathbb{R}^{d \times d} \text{ has full rank}.$$

```quote
Let ${U_{(0)}}\in\mathbb{R}^{d\times d}$ be any full rank initialization, gradient descent updates in $U$ are given by,
```

> [!notation]
> - $U$ — the factor matrix, with the predictor $W = UU^\top$.
> - $U_0$ — the initial factor, taken to be of full rank.

## Remarks

- The condition is on the rank of the initial factor alone and puts no restriction on its scale, in contrast to [[Full-rank initialization at vanishing scale]], which additionally takes the scale to zero and is about the limit as it does.
- A full-rank factor needs a square factorization, $U$ with as many columns as rows, so that the product $UU^\top$ can reach every positive semidefinite matrix.