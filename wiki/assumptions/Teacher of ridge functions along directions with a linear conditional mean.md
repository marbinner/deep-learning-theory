---
type: assumption
summary: "The label is a sum of one nonlinear function of several projections of the input, and the mean of the input given each projection is linear in it, as for Gaussian or elliptical inputs."
axis: [data, target]
source: "[[rawal2026theory]]"
locator: "Eq. (1) and Assumption 2.1 (b) and (d), Section 2"
review: draft
---

The label is

$$y = \sum_{k=1}^{r} \beta_k \, \varphi(g_k) , \qquad g_k = \frac{v_k^\top x}{s_k} , \qquad s_k^2 = v_k^\top \Sigma v_k , \qquad \beta_k \ne 0 ,$$

with unit vectors $v_1, \dots, v_r$ and the activation $\varphi$ of the student. The vectors need not be orthogonal. For each of them the mean of the input given the projection is linear, $\mathbb{E}[x \mid v_k^\top x] = \Sigma v_k \, v_k^\top x / s_k^2$. The projections $g_1, \dots, g_r$ have one distribution, and $\mathbb{E}[g_k \varphi(g_k)] > 0$.

```quote
where $r^{*}\in\mathbb{N}$, $v_{1},\dots,v_{r^{*}}$ are (not necessarily linearly independent) unit vectors and $\Sigma$ is the input covariance. Each mode is a nonlinear feature along one input direction $v_{k}$, with signed amplitude $\beta_{k}$. [...] It is the linearity condition introduced by Li (1991) for sliced inverse regression and studied in high dimensions by Hall and Li (1993); Leeb (2013) and holds for every elliptical law.
```

> [!notation]
> - $r$ — the number of ridge functions of the teacher.
> - $\beta_k$ — the amplitude of ridge function $k$.
> - $v_k$ — the direction of ridge function $k$, a unit vector.
> - $s_k$ — the standard deviation of the projection of the input on $v_k$.
> - $g_k$ — the projection of the input on $v_k$, scaled to unit variance.
