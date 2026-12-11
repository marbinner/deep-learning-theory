---
type: definition
kind: object
summary: The norm of a matrix that measures how much it can stretch a vector, from a norm on its input space to a norm on its output space.
source: "[[bernstein2024old]]"
locator: "Definition 1"
review: draft
---

**The induced operator norm** of a matrix $A \in \mathbb{R}^{d_{\mathrm{out}} \times d_{\mathrm{in}}}$ from the norm $\lVert \cdot \rVert_\alpha$ on $\mathbb{R}^{d_{\mathrm{in}}}$ to the norm $\lVert \cdot \rVert_\beta$ on $\mathbb{R}^{d_{\mathrm{out}}}$ is

$$\lVert A \rVert_{\alpha \to \beta} = \max_{x \neq 0} \; \frac{\lVert A x \rVert_\beta}{\lVert x \rVert_\alpha} ,$$

the largest factor by which $A$ can stretch a nonzero vector, measured in the two norms. With the same norm on both sides, the Euclidean norm gives the spectral norm $\lVert A \rVert_{\ell_2 \to \ell_2}$, the largest singular value of $A$, and the $\ell_1$ to $\ell_\infty$ norm is the largest absolute entry of $A$.

```quote
#### Definition 1 (Induced operator norm) . Given a matrix ${\bm{M}}\in\mathbb{R}^{d_{\mathrm{out}}\times d_{\mathrm{in}}}$ and two normed vector spaces $(\mathbb{R}^{d_{\mathrm{in}}},\|{\cdot}\|_{\alpha})$ and $(\mathbb{R}^{d_{\mathrm{out}}},\|{\cdot}\|_{\beta})$, the “$\alpha$ to $\beta$” induced operator norm is given by: $$\|{{\bm{M}}}\|_{\alpha\to\beta}=\max_{\begin{subarray}{c}{\bm{x}}\in\mathbb{R}^{d_{\mathrm{in}}}\end{subarray}}\frac{\|{{\bm{M}}{\bm{x}}}\|_{\beta}}{\|{{\bm{x}}}\|_{\alpha}}.$$
```

> [!notation]
> - $A$ — a matrix, with $d_{\mathrm{out}}$ rows and $d_{\mathrm{in}}$ columns.
> - $\alpha$ — the label of the norm on the input space of the matrix.
> - $\beta$ — the label of the norm on the output space of the matrix.

## Remarks

- The source writes the matrix as `\bm{M}` and the vector as `\bm{x}`; this note writes $A$ and the wiki's $x$.
- The $\ell_1$ to $\ell_\infty$ norm of a matrix is its largest absolute entry, and the $\ell_1$ to $\ell_p$ norm is the largest $\ell_p$ norm of a column; the source gives both in closed form (Proposition 8).
- A norm on the weights of a network is a norm on the whole list of its weight matrices. The induced operator norm is one norm on one matrix, and a norm on a list of matrices is built from it, for example by taking the largest over the layers.
