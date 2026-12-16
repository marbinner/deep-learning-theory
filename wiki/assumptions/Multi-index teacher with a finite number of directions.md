---
type: assumption
aliases: [Finite multi-index teacher]
summary: The labels are a smooth fixed function of a fixed finite number of orthonormal directions, with zero Gaussian mean.
axis: target
source: "[[dandi2023how]]"
locator: "Assumption 1, Assumption 4 and Assumption 5"
review: draft
---

There is a fixed number $r$ of orthonormal directions $v_1^\star, \dots, v_r^\star \in \mathbb{R}^d$ and a fixed function $g: \mathbb{R}^r \to \mathbb{R}$ such that the labels are

$$y = f^\star(x) = g\bigl(v_1^{\star\top} x, \dots, v_r^{\star\top} x\bigr),$$

with no label noise. The function $g$ has zero Hermite expansion coefficient of degree zero, is continuous and differentiable except possibly at a finite set of points, and its first two derivatives are bounded. Its first Hermite coefficient is not assumed to vanish; the statements that need a nonzero linear component say so.

```quote
The training inputs $\bm{z}^{\nu}\in\mathbb{R}^{d}$ are independently drawn from the Gaussian distribution $\mathcal{N}(0,I_{d})$. Further, we assume that the target function $y^{\nu}=f^{\star}(\bm{z})$ depends only on a few relevant directions. In other words, there exists a fixed number of orthonormal vectors $(\bm{w}_{1},\dots,\bm{w}_{r})$ and a fixed function $g^{\star}:\mathbb{R}^{r}\to\mathbb{R}$ such that

$$y=f^{\star}(\bm{z})\coloneqq g^{\star}(\langle\bm{w_{1}}^{\star},\bm{z}\rangle,\dots,\langle\bm{w_{r}}^{\star},\bm{z}\rangle).$$

(8)
[...]
The teacher function $f^{\star}$ and the student activation $\sigma$ both have their zero-th Hermite coefficient equal to 0.
[...]
Both the student activation $\sigma$ and $g^{*}$ are continuous, and differentiable except possibly on a finite set of points. Further, the first two derivatives of $g^{\star}$ and the first three derivatives of $\sigma$ are bounded in $\mathbb{R}$.
```

> [!notation]
> - $r$ — the number of orthonormal directions of the teacher.
> - $v$ — an orthonormal direction of the teacher, with $v_i^\star$ the $i$-th such direction.
> - $g$ — the link function of the teacher, a function of the projections on those directions.

## Remarks

- The source writes the directions as `\bm{w}_i^\star` and the link as `g^\star`; this note writes $v_i^\star$ and $g$, because $w$ is the wiki's weight vector and a star below marks the truth.
- The source states the Gaussian input distribution in the same assumption; here that is a separate condition, [[Isotropic Gaussian covariates]].
- The source's Assumption 4 and Assumption 5 also restrict the student activation; that part is recorded separately as [[Smooth activation with zero Gaussian mean and bounded derivatives]].
