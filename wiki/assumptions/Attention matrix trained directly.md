---
type: assumption
summary: The attention matrix itself is the trained parameter, not a product of factors, and the scores enter the loss with their mean subtracted.
axis: architecture
source: "[[xu2026highdimensional]]"
locator: "Appendix E, Eqs. (395) and (396)"
review: draft
---

Every trained attention matrix $A_k\in\mathbb R^{d\times d}$ is a parameter by itself. SGD moves all its entries, and the weight decay acts on it. No factorization into a query and a key matrix is used, so $A_k$ need not be symmetric or positive semi-definite. The scores enter the loss with their mean subtracted.

```quote
In this section, we study online SGD directly over the attention matrices $\{S_{k}\}_{k=1}^{K}$.
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix, in $\mathbb R^{d\times d}$.

## Remarks

- The source compares this form with a [[Tied attention matrix|tied]] and an [[Untied attention matrix|untied]] product of factors. It says that the three can describe closely related predictors and that they differ in how they train (Section 1).
