---
type: assumption
summary: The labels come from a sparse coefficient vector whose magnitudes are separated by more than the error of the restricted isometry property.
axis: target
source: "[[pesme2023saddle]]"
locator: "Section 3.3"
review: draft
---

The labels come from a coefficient vector $\beta^\star$ with $r$ nonzero coordinates, $y_i = x_i^\top \beta^\star$ for every training example. Written with the coordinates ordered by magnitude, $|\beta^\star_1| \ge \cdots \ge |\beta^\star_r| > 0$, the smallest gap $g$ between two neighbouring magnitudes is large compared with the error that the restricted isometry property allows: $5 \varepsilon \lVert \beta^\star \rVert < g / 2$.

```quote
(Gap assumption) Furthermore we assume that the $r$-sparse vector $\beta^{\star}$ has coordinates which have a “sufficient gap’. W.l.o.g we write $\beta^{\star}=(\beta^{\star}_{1},\dots,\beta^{\star}_{r},0,\dots,0)$ with $|\beta^{\star}_{1}|\geq\dots\geq|\beta^{\star}_{r}|>0$ and we define $\lambda\coloneqq\min_{i\in[r]}(|\beta^{\star}_{i}|-|\beta^{\star}_{i+1}|)\geq 0$ which corresponds to the smallest gap between the entries of $|\beta^{\star}|$. We assume that $5\tilde{\varepsilon}\|\beta^{\star}\|_{2}<\lambda/2$ and we let $\varepsilon\coloneqq 5\tilde{\varepsilon}$.
```

> [!notation]
> - $\beta^\star$ — the coefficient vector that the labels come from.
> - $g$ — the smallest gap between the magnitudes of two neighbouring coordinates of $\beta^\star$.
> - $r$ — the number of nonzero coordinates of the target.
> - $\varepsilon$ — the constant of the restricted isometry property.

## Remarks

- The source writes the gap as `\lambda`, which the wiki keeps for the strength of a penalty.
- The condition needs the constant of the restricted isometry property, which is declared here and in [[Restricted isometry property of the design matrix]] with the same meaning; the source writes it `\tilde{\varepsilon}`.
- The labels are exactly linear in the target, with no noise, so the smallest value of the loss is zero.
