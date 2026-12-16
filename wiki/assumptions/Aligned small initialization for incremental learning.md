---
type: assumption
summary: Gradient descent starts from a small scale times a fixed unit-norm matrix whose projection onto each top singular subspace of the target is bounded below.
axis: initialization
source: "[[jin2023understanding]]"
locator: "Section 3.1 and Assumption 3.2"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

Gradient descent on the factorized matrix sensing objective starts from

$$U_{\alpha,0} = \alpha \bar U \in \mathbb{R}^{D \times \hat r}, \qquad \lVert \bar U \rVert = 1, \qquad \alpha \to 0,$$

where $\hat r$ is the number of columns of the factor and the fixed direction $\bar U$ satisfies, for some constant $\rho > 0$,

$$\sigma_{\min}\bigl( V_s^\top \bar U \bigr) \ge \rho \qquad \text{for all } 1 \le s \le \min(\hat r, r_\star),$$

where $V_s \in \mathbb{R}^{D \times s}$ is the matrix of the top $s$ left singular vectors of the target factor $U^\star$.

```quote
We specifically focus on GD with small initialization: letting ${\bm{U}}_{0}=\alpha\bar{{\bm{U}}}$
for some matrix $\bar{{\bm{U}}}\in\mathbb{R}^{d\times\hat{r}}$ with $\|\bar{{\bm{U}}}\|=1$, we are
interested in the trajectory of GD when $\alpha\to 0$.
[...]
#### Assumption 3.2 .

For all $1\leq s\leq\hat{r}\land r_{*}$,
$\sigma_{\min}\left({\bm{V}}_{{\bm{X}}_{s}}^{\top}\bar{{\bm{U}}}\right)\geq\rho$ for some constant $\rho>0$,
where ${\bm{V}}_{{\bm{X}}_{s}}$ is defined as Definition 3.1.
```

> [!notation]
> - $\hat r$ — the number of columns of the factor $U$, the factorization dimension.
> - $\bar U$ — the fixed direction of the initialization, of unit spectral norm.
> - $\alpha$ — the scale of the initialization.
> - $\rho$ — the lower bound on the smallest singular value of the projected initialization.
> - $V_s$ — the matrix of the top $s$ left singular vectors of the target factor $U^\star$.
> - $s$ — the rank index.
> - $\sigma_{\min}(\cdot)$ — the smallest singular value of a matrix.

## Remarks

- The source writes the target factor as `X`, its top-$s$ singular vectors as `V_{X_s}`, the number of columns as `\hat{r}`, and the rank as `r_*`; this note uses $U^\star$, $V_s$, $\hat r$ and $r_\star$.
- The source says Assumption 3.2 holds with high probability for a Gaussian initialization $\bar U$ with independent entries of variance $1/\hat r$, with a positive lower bound $\rho$ depending on the dimensions ([[jin2023understanding]], Proposition 3.2).
