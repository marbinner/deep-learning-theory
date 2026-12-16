---
type: assumption
summary: The target is a positive semidefinite matrix of rank r star with distinct nonzero singular values.
axis: target
source: "[[jin2023understanding]]"
locator: "Section 3.1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The target of [[Matrix factorization regression|matrix sensing]] is a positive semidefinite matrix $Z^\star \in \mathbb{R}^{D \times D}$ of rank $r_\star$, written as

$$Z^\star = U^\star U^{\star\top},$$

where $U^\star \in \mathbb{R}^{D \times r_\star}$ has orthogonal columns and singular values $a_1 \ge a_2 \ge \dots \ge a_{r_\star} > 0$. The nonzero singular values of $Z^\star$ are distinct:

$$a_1^2 > a_2^2 > \dots > a_{r_\star}^2 > 0.$$

Set $a_{r_\star+1} := 0$ and

$$\kappa := \frac{a_1^2}{\min_{1 \le s \le r_\star} (a_s^2 - a_{s+1}^2)} .$$

```quote
For the matrix sensing problem Equation 1, we write the ground-truth
matrix as ${\bm{Z}}^{*}={\bm{X}}{\bm{X}}^{\top}$ for some ${\bm{X}}=\left[{\bm{v}}_{1},{\bm{v}}_{2},\cdots,{\bm{v}}_{r_{*}}\right]\in\mathbb{R}^{d\times r_{*}}$ with orthogonal columns from an orthogonal basis $\{{\bm{v}}_{i}:i\in[d]\}$ of $\mathbb{R}^{d}$. We denote
the singular values of ${\bm{X}}$ as $\sigma_{1},\sigma_{2},\dots,\sigma_{r_{*}}$, then
the singular values of ${\bm{Z}}^{*}$ are $\sigma_{1}^{2},\sigma_{2}^{2},\dots,\sigma_{r_{*}}^{2}$. We set $\sigma_{r_{*}+1}:=0$ for convenience. For simplicity,
we only consider the case where ${\bm{Z}}^{*}$ has distinct singular values, i.e.,
$\sigma_{1}^{2}>\sigma_{2}^{2}>\cdots>\sigma^{2}_{r_{*}}>0$.
We use $\kappa:=\frac{\sigma_{1}^{2}}{\min_{1\leq s\leq r_{*}}\{\sigma_{s}^{2}-\sigma_{s+1}^{2}\}}$ to quantify the degeneracy of the singular values of
${\bm{Z}}^{*}$.
```

> [!notation]
> - $r_\star$ — the rank of the positive semidefinite target $Z^\star$.
> - $U^\star$ — the target factor, with $Z^\star = U^\star U^{\star\top}$ and orthogonal columns.
> - $a_i$ — the $i$-th singular value of $U^\star$, so $a_i^2$ is the $i$-th singular value of $Z^\star$.
> - $s$ — the rank index.
> - $\kappa$ — the condition measure of the target's singular-value gaps.

## Remarks

- The source writes the target factor as `X`, its columns as `v_i`, its singular values as `\sigma_i`, and the rank as `r_*`; this note uses $U^\star$, $a_i$ and $r_\star$, reserving $\sigma$ for standard deviations.
- The source says the ground truth has distinct singular values for simplicity of the analysis; the best rank-$s$ solution is unique under this condition and the restricted isometry assumption ([[jin2023understanding]], Lemma 4.2).
