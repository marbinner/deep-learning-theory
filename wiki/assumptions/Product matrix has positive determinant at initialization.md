---
type: assumption
summary: The product of the factor matrices of a deep matrix factorization has a positive determinant at initialization.
axis: initialization
source: "[[razin2020implicit]]"
locator: "Theorem 1 and Proposition 3"
models: ["[[Matrix factorization]]"]
review: draft
---

The product matrix $W_{L:1}(0) = W^{(L)}(0) \cdots W^{(1)}(0)$ of a [[deep matrix factorization]] has positive determinant, $\det(W_{L:1}(0)) > 0$.

```quote
If $W\in{\mathbb{R}}^{d,d}$ is a random matrix whose entries are drawn independently from continuous distributions, each symmetric about the origin, then $\Pr(\det(W)>0)=\Pr(\det(W)<0)=0.5$.
```

## Remarks

- The condition is the hypothesis of [[razin2020implicit]]'s Theorem 1: it is what makes the determinant of the product keep its sign along the flow, and with it the lower bound on the norms that drives them to infinity.
- It holds with probability one half when the factors are random matrices with entries drawn independently from continuous distributions symmetric about the origin (Proposition 3 of [[razin2020implicit]]), and rescaling the initialization does not change the sign of the determinant.
- The condition says nothing about the size of the initialization: it is compatible with an arbitrarily small one.
