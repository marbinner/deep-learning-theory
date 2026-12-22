---
type: assumption
summary: "The law of the input does not change when coordinates change sign, and sums of the squared coordinates with weights that add up to zero vary no more than for independent coordinates, up to a constant."
axis: data
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Closure of training on a small state]]", "[[Effective dynamics of summary statistics]]"]
review: draft
---

- **Signs.** For every choice of signs, the vector $(\pm x_1,\dots,\pm x_d)$ has the same law as $x$.
- **Length.** Every coordinate has the variance one, and $r=\lVert x\rVert^2/d$, whose mean is then one, has $\mathbb{E}\,r^2\le\kappa$.
- **Contrasts.** For all numbers $\beta_1,\dots,\beta_d$ with $\beta_1+\dots+\beta_d=0$

$$\mathbb{E}\Bigl(\sum_{j=1}^d \beta_j\,x_j^2\Bigr)^2\le\kappa\sum_{j=1}^d \beta_j^2 .$$

The number $\kappa$ does not depend on the dimension. The coordinates may depend on one another.

> [!notation]
> - $r$ — the squared length of an input divided by the dimension.
> - $\kappa$ — a bound that does not depend on the dimension.
> - $\beta_j$ — real numbers that add up to zero.

## Remarks

- **Why contrasts.** A factor that is common to all coordinates multiplies every $x_j^2$ in the same way. It drops out of the sums and shows in $r$ only. So the condition allows inputs whose length varies, and forbids large groups of coordinates that vary together against the others.
- **Independent coordinates** with symmetric laws and variance one meet it if $\kappa$ is at least $1+\operatorname{Var}(x_j^2)$ for every $j$, since then the left side is $\sum_j\beta_j^2\operatorname{Var}(x_j^2)$.
- **Convex bodies.** Let $x$ be uniform in a convex body that is symmetric under changes of sign, or have a sign-symmetric log-concave density, with $\mathbb{E}\,x_j^2=1$. Then the condition holds with $\kappa=32$. [[klartag2009berry]] (Corollary 5) shows that a sum of the squared coordinates with non-negative weights has a variance of at most 16 times the sum of the squared weights. Splitting the numbers $\beta_j$ into the positive and the negative ones costs a factor of two. With equal weights it also gives $\operatorname{Var}(r)\le16/d$.
- **Rotation-invariant inputs** with $\mathbb{E}\,r^2<\infty$, scaled to variance one, meet it with $\kappa=2\,\mathbb{E}\,r^2$. Signs times one common random size meet it with $\kappa=\mathbb{E}\,r^2$, since all contrasts are zero.
- **What it excludes.** Inputs with a mean, with correlated coordinates, or with coordinates whose third moment is not zero. Also inputs in which a large group of coordinates, up to one half of all, has a random factor of its own. The contrast of this group against the rest then has a second moment of the order of the square of the size of the group, and the condition allows only the order of the size.
