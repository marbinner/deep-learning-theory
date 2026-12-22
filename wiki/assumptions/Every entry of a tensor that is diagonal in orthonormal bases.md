---
type: assumption
summary: The model is fitted to all entries of a target tensor that is a sum of positive multiples of rank-one tensors built from one orthonormal basis for each mode.
axis: [data, target]
source: "[[yarotsky2026vanishing]]"
locator: "Eqs. (2) and (3), Section 2"
review: draft
---

The target is a tensor of order $\nu$ with sides of length $N$,

$$A^\star = \sum_{i=1}^{N} s_i \; e_i^{(1)} \otimes e_i^{(2)} \otimes \dots \otimes e_i^{(\nu)} , \qquad s_i > 0 ,$$

where $e_1^{(a)}, \dots, e_N^{(a)}$ is an orthonormal basis for each mode $a$. The training data are all $N^\nu$ entries of $A^\star$, each with the same weight: the objective is $\frac12 \lVert \hat A - A^\star \rVert^2$ for the output $\hat A$ of the model, where the squared norm of a tensor is the sum of the squared absolute values of its entries. The bases of different modes may differ. The target has $N$ components, one for each basis vector.

```quote
where $\{\mathbf{e}_{i}^{(a)}\}_{i=1}^{p}$ is an orthonormal basis in each mode $a$. We assume all diagonal coefficients are nonzero; their signs or complex phases can be absorbed into the corresponding basis vectors, giving $\lambda_{i}>0$ without loss of generality. The orthonormal bases $\{\mathbf{e}_{i}^{(a)}\}$ need not coincide with the original coordinate bases;
```

> [!notation]
> - $A^\star$ — the target tensor.
> - $\hat A$ — the tensor that the model computes.
> - $\nu$ — the order of the tensor: the number of its modes.
> - $N$ — the length of each side of the tensor.
> - $s_i$ — the size of component $i$ of the target.
> - $e_i^{(a)}$ — the basis vector of component $i$ in mode $a$.
> - $a$ — the index of a mode, from $1$ to $\nu$.

## Remarks

Every square matrix of full rank has this form, by its singular value decomposition. Most tensors of order three or more do not.
