---
type: definition
kind: object
summary: A target function that depends on the input only through r linear projections, with the projections fixed by an orthonormal matrix of index directions.
axis: target
source: "[[zhang2026neural]]"
locator: "Section 2"
models: ["[[Multi-index models]]"]
review: draft
---

A **multi-index model** is a target function that depends on the input only through $r$ linear projections: with a link function $g : \mathbb{R}^r \to \mathbb{R}$ and a matrix $U \in \mathbb{R}^{r \times d}$ whose rows $u_1, \dots, u_r$ are orthonormal, the target is

$$f^\star(x) = g(Ux) = g(u_1^\top x, \dots, u_r^\top x).$$

The rows $u_1, \dots, u_r$ are the index directions of the target, $r$ is its number of indices, and their span $\mathcal{U}$ is its index subspace. The model is a [[Single-index models|single-index model]] when $r = 1$, and its target is linear in $x$ when $g$ is linear.

```quote
Our target follows a multi-index model $f^{*}({\bm{x}})=g^{*}({\bm{U}}{\bm{x}})$ with hidden directions ${\bm{U}}\in\mathbb{R}^{r\times d}$ and the link function $g^{*}:\mathbb{R}^{r}\rightarrow\mathbb{R}$. We assume ${\bm{U}}$ has orthogonal unit rows without loss of generality.
```

> [!notation]
> - $U$ — the matrix whose rows are the $r$ index directions of the target.
> - $u$ — an index direction of the target; the rows of $U$ are $u_1, \dots, u_r$.
> - $r$ — the number of relevant directions of the target.
> - $g$ — the link function of the target, a function of the $r$ relevant directions.
> - $\mathcal{U}$ — the index subspace of the target, the span of its index directions.

## Remarks

- The definition fixes the target only. The distribution of the inputs, the network that is trained and the algorithm that trains it are conditions of a result that holds for the model, and a result names them separately.
- A multi-index model whose link is a polynomial and whose directions are linearly independent is the target of [[Low-degree polynomial target on a low-dimensional subspace]]; one whose link is a Hermite series starting at degree 2, with orthogonal directions, is the target of [[Orthogonal multi-index target]].
- When $r = d$ the model is a general function of the input, and the low-dimensional structure that makes it learnable is $r \ll d$. The sources on this page take $r$ much smaller than $d$; [[zhang2026neural]] treats it as an absolute constant, and [[ren2024learning]] allows it to grow with $d$ and tracks the sample size in it.
