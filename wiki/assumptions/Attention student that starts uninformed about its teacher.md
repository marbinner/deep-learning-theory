---
type: assumption
summary: At initialization the trained tied attention matrix, with its trace removed, has no overlap with the teacher matrix and no mixed moments of third order with it, while its trace is positive and the teacher is not a multiple of the identity.
axis: [initialization, target]
source: "[[xu2026highdimensional]]"
locator: "Assumption 3"
review: draft
---

There is one trained [[Tied attention matrix|tied attention matrix]] $A_1$, the student, and one fixed matrix $A_2$, the teacher. Write $\mathring A_k=A_k-\frac1d\operatorname{tr}(A_k)I_d$ for the matrix without its trace. At initialization, as $d\to\infty$,

$$\frac1d\operatorname{tr}\mathring A_1\mathring A_2\to0,\qquad \frac1d\operatorname{tr}\mathring A_1^2\mathring A_2\to0,\qquad \frac1d\operatorname{tr}\mathring A_1\mathring A_2^2\to0 .$$

Moreover $\frac1d\operatorname{tr}A_1$ tends to a positive number, and so does $\frac1d\operatorname{tr}\mathring A_2^2$.

```quote
Assumption 3 places the student on an uninformative manifold: its centered overlap with the teacher, as well as the mixed third-order centered moments vanish asymptotically at initialization. An independently initialized Gaussian $W_{1}(0)$ satisfies these conditions.
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $A_2$ — the fixed attention matrix of the teacher.
> - $\mathring A_k$ — the $k$-th attention matrix minus the multiple of the identity that has the same trace.

## Remarks

- A positive trace is automatic for a tied matrix that is not zero.
