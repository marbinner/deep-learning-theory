---
type: definition
kind: quantity
summary: The first Hermite degree at which a polynomial transform of a single-index label has a non-zero coefficient.
source: "[[arnaboldi2024repetita]]"
locator: "Definition 2"
review: draft
---

Let $z \sim \mathcal{N}(0,1)$ and let $h^\star : \mathbb{R} \to \mathbb{R}$ be the link of a single-index target on a standard unit direction. The **polynomial generative exponent** $\ell_p^\star$ is the smallest integer $k \ge 1$ for which there exists a real polynomial $P$ such that

$$\mathbb{E}\bigl[P(h^\star(z))\,\mathrm{He}_k(z)\bigr] \ne 0,$$

where $\mathrm{He}_k$ is the $k$-th Hermite polynomial. It is a restriction of the generative exponent to polynomial transformations of the label.

```quote
We define $\ell^{\star}_{p}$ as the smallest integer $k$ such that there exists a polynomial $p\mathrel{\mathop{\mathchar 58\relax}}\mathbb{R}\rightarrow\mathbb{R}$ with:

$$\mathbb{E}_{x\sim\mathcal{N}(0,1)}\left[p(h^{\star}(x))H_{k}(x)\right]\neq 0,$$

(11)
```

> [!notation]
> - $\ell_p^\star$ — the polynomial generative exponent: the smallest Hermite degree visible after a polynomial transform of the label.
> - $h^\star$ — the link function of the single-index target.
> - $P$ — a real polynomial acting on the label.
> - $\mathrm{He}_k$ — the $k$-th Hermite polynomial.
> - $z$ — the scalar projection of the input, a standard normal variable.

## Remarks

- The source writes the link as $h^\star$ and the transforming polynomial as `p`; this note writes the polynomial $P$, because $p$ is the number of parameters in the wiki.
- Unlike the full [[Generative exponent]], which allows any square-integrable transformation of the label, this exponent restricts the transformation to polynomials. The two agree for polynomial links of fixed degree, where all label transformations that matter can be taken polynomial; for general links the polynomial version can be larger.
- For a multi-index target the source takes the minimum of the directional exponents and defines the minimal target subspace in [[Minimal subspace of a multi-index target]].
