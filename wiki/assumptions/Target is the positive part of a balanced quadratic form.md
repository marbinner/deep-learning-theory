---
type: assumption
summary: The target is the positive part of a quadratic form, minus its mean, whose matrix has two eigenvalues of opposite sign and equal multiplicity.
axis: target
source: "[[nichani2023provable]]"
locator: "Theorem 4"
review: draft
---

The dimension $d$ is even, and the target is

$$f^\star(x) = \max\bigl(0,\, x^\top A x\bigr) - c_0,$$

where $A$ is a symmetric $d \times d$ matrix with the eigenvalues $1/\sqrt{d}$ and $-1/\sqrt{d}$, each of multiplicity $d/2$, and the constant $c_0$ makes the mean of $f^\star$ over the inputs zero. The labels have no noise.

> [!notation]
> - $A$ — the matrix of the quadratic form.
> - $c_0$ — the mean of $\max(0, x^\top A x)$ over the inputs.

```quote
Consider the target function $f^{*}(x)=\mathrm{ReLU}(x^{T}Ax)-c_{0}$, where [...] for some orthogonal matrix $U$ and $c_{0}=\E_{x\sim\nu}\quantity[\mathrm{ReLU}(x^TAx)]$.
```

## Remarks

- The source writes $A$ as $1/\sqrt{d}$ times the matrix that exchanges the first and the second half of the coordinates in some orthonormal basis. That matrix has the eigenvalues $1$ and $-1$, each $d/2$ times, which gives the form above.
- Up to the factor $1/\sqrt{d}$, the quadratic form is the squared length of the projection of $x$ on a subspace of dimension $d/2$, minus the squared length of the rest of $x$. This is the example that the source gives after its theorem.
- The target is built in two steps: a quadratic function of the input, and a function of the number that comes out.
