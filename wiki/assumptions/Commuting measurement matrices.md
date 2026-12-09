---
type: assumption
summary: The measurement matrices of a matrix regression problem commute with one another.
axis: data
source: "[[gunasekar2017implicit]]"
locator: "Section 4 and Theorem 1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The measurement matrices of [[matrix factorization regression]] commute pairwise: $A_i A_j = A_j A_i$ for all $i$ and $j$.

```quote
We will prove our conjecture for the special case where the matrices $A_{i}$ commute, and discuss the more challenging non-commutative case.
```

## Remarks

Symmetric matrices that commute have a common basis of eigenvectors. Every measurement then reads the matrix in that one basis, which is what the source's proof uses.
