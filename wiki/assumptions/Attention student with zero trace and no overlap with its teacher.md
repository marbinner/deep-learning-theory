---
type: assumption
summary: At initialization the trained attention matrix has a bounded operator norm, a normalized trace that tends to zero and no overlap with the teacher matrix or its transpose, and the teacher is not a multiple of the identity.
axis: [initialization, target]
source: "[[xu2026highdimensional]]"
locator: "Assumption 9, items 2 and 3, and Assumption 10"
review: draft
---

There is one trained attention matrix $A_1$, the student, and one fixed matrix $A_2$, the teacher. At initialization, as $d\to\infty$,

$$\frac1d\operatorname{tr}A_1\to0,\qquad \frac1d\operatorname{tr}A_1A_2\to0,\qquad \frac1d\operatorname{tr}A_1A_2^\top\to0 .$$

The operator norms of both matrices stay below a constant that does not depend on $d$, and the normalized traces of the matrices and of the products of two of them converge. With its trace removed, the teacher keeps a Frobenius norm of order $\sqrt d$.

```quote
Moreover, the teacher is informative in the sense that $a_{+}+a_{-}>0$.
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $A_2$ — the fixed attention matrix of the teacher.

## Remarks

- A student with independent centred Gaussian entries of variance of order $1/d$ is an example.
- A [[Tied attention matrix|tied matrix]] cannot start like this unless it is close to zero, because it is positive semi-definite. The matching condition for it is [[Attention student that starts uninformed about its teacher]].
