---
type: assumption
aliases: [Independent data coordinates]
summary: All entries of the training matrix are independent, so the data vectors have independent coordinates.
axis: data
source: "[[tsigler2022benign]]"
locator: "Section 4"
models: ["[[Linear regression]]"]
review: draft
---

Every entry of the training matrix $X$ is independent: the coordinates of the data vectors are independent random variables.

```quote
IndepCoord

Assume that all elements of matrix $X$ are independent (i.e., data vectors have independent coordinates).
```

## Remarks

- This is the assumption of the lower bounds of [[tsigler2022benign]] on the variance of ridge regression; together with [[sign-symmetric coefficient prior]] it yields [[Negative regularization can be optimal when the tail is too regularizing]].
- It restricts the joint law of the coordinates inside and across the data vectors; it is neither [[independent features with unit variance|independent features with unit variance]] nor [[isotropic gaussian covariates|isotropic Gaussian covariates]], each of which adds a distributional shape that this assumption does not require.
- In the source it is one of the two assumptions that replace [[noncritical ridge regularization]] and [[bounded condition number of the tail Gram matrix]] for lower bounds, because the bound-through-condition-number strategy does not produce lower bounds.