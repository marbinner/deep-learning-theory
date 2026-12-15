---
type: assumption
summary: The design matrix preserves the squared norm of every combination of up to 4r columns to within a small constant, with delta_3r + 3 delta_4r < 2.
axis: data
source: "[[candes2006stable]]"
locator: "Section 1.1 and Theorem 1"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be a design matrix whose rows are the linear measurements. For an integer $s$, let $\delta_s$ be the smallest constant such that

$$(1 - \delta_s) \lVert c \rVert^2 \le \frac{1}{n} \lVert X_T c \rVert^2 \le (1 + \delta_s) \lVert c \rVert^2$$

for every set $T$ of at most $s$ column indices and every coefficient vector $c \in \mathbb{R}^{|T|}$. The condition is that for $s = r$ the restricted isometry constants satisfy

$$\delta_{3r} + 3 \delta_{4r} < 2 .$$

```quote
The first result of this paper shows that contrary to the belief
expressed above, the solution to $(P_{2})$ recovers an unknown sparse
object with an error at most proportional to the noise level. Our
condition for stable recovery again involves the restricted isometry
constants. [...] Let $S$ be such that $\delta_{3S}+3\delta_{4S}<2$.
```

> [!notation]
> - $\delta$ — the restricted isometry constant of the design matrix, at the order written in its subscript.
> - $s$ — an integer upper bound on the number of columns in a set.
> - $T$ — a set of column indices of the design matrix, of size at most $s$.
> - $c$ — a coefficient vector supported on $T$.
> - $r$ — the number of nonzero coordinates of the target.

## Remarks

- The source writes `A` for the measurement matrix and `S` for the sparsity; this note writes the design matrix $X$, obtained by scaling the source's matrix by $\sqrt{n}$, and writes $r$. The source defines its constants by requiring the squared norm of its submatrix applied to $c$ to lie between $(1-\delta_s)\lVert c\rVert^2$ and $(1+\delta_s)\lVert c\rVert^2$; dividing by $n$ for $X$ gives the definition above.
- The weaker condition of order $2r$ with constant below $\sqrt{2} - 1$ is [[Restricted isometry property of the design matrix]]; this note is stronger in the order it controls and states the combination of constants that Theorem 1 of the source assumes.
- The condition is on the design matrix alone. Theorem 1 also assumes the target is $r$-sparse ([[The target signal is r-sparse]]) and bounds the measurement error ([[Bounded measurement noise]]).
