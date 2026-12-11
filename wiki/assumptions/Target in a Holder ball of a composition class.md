---
type: assumption
title: "Target in a Hölder ball of a composition class"
summary: The target is a composition of maps whose components each lie in a Hölder ball of bounded smoothness and depend on at most a fixed number of variables.
axis: target
source: "[[schmidt2020nonparametric]]"
locator: "Section 3, Eq. (6) and the class of compositions; the three examples in Section 4"
review: draft
---

The target $f^\star$ is a composition

$$f^\star = g_Q \circ g_{Q-1} \circ \ldots \circ g_1 \circ g_0 ,$$

where each $g_i$ maps a box in $\mathbb{R}^{d_i}$ into a box in $\mathbb{R}^{d_{i+1}}$, and each component $g_{ij}$ of $g_i$ lies in a Hölder ball of smoothness index $\beta_i$ and radius $\rho$ and depends on at most $u_i$ of its $d_i$ input variables. The class of all such targets is $\mathcal{G}$. The depth $Q$ of the composition, the dimensions $d_i$, the numbers of active variables $u_i$, the smoothness indices $\beta_i$ and the radius $\rho$ are fixed by the statement that uses the assumption.

```quote
We assume that the regression function $f_{0}$ is a composition of several functions, that is, [...] with $g_{i}:[a_{i},b_{i}]^{d_{i}}\rightarrow[a_{i+1},b_{i+1}]^{d_{i+1}}.$ Denote by $g_{i}=(g_{ij})_{j=1,\ldots,d_{i+1}}^{\top}$ the components of $g_{i}$ and let $t_{i}$ be the maximal number of variables on which each of the $g_{ij}$ depends on. [...] We assume that each of the functions $g_{ij}$ has Hölder smoothness $\beta_{i}.$ [...] and the underlying function space becomes [...]
```

> [!notation]
> - $Q$ — the number of maps in the composition; the source writes it `q`.
> - $g_i$ — the $i$-th map of the composition; each of its components is a function of at most $u_i$ of its inputs, written in the source as a subscripted pair of the map's name and the component's index.
> - $u_i$ — the maximal number of variables on which one component of $g_i$ depends; the source writes it `t_i`.
> - $\beta_i$ — the Hölder smoothness index of every component of $g_i$.
> - $\rho$ — the radius of the Hölder balls of the components; the source writes it `K`.
> - $\mathcal{G}$ — the class of targets that are compositions of the maps $g_i$, each component of which lies in a Hölder ball of the stated smoothness and radius; the source writes it with a script letter and takes the depth, the dimension vector, the active-variable vector and the smoothness vector as arguments.

## Remarks

- The source's class is written `𝒢` and takes the composition depth, the dimension vector, the active-variable vector and the smoothness vector as arguments; this note writes the depth $Q$ and the active-variable count $u_i$, because the letters the source uses for them carry other meanings on this wiki, and writes the radius $\rho$ for the same reason.
- The composition and the pairs $(\beta_i, u_i)$ are not identifiable: the same function can be written as a composition in many ways, and the source says one should always pick the representation that leads to the fastest rate (Section 3). The assumption is therefore about the existence of one such representation.
- Additive models, generalized additive models and sparse tensor decompositions are instances of the class: an additive function is $g_1 \circ g_0$ with $g_0$ a vector of univariate functions and $g_1$ the sum, and a sparse tensor is a composition whose middle layer performs the multiplications (Section 4).
- Nothing here says how large the input dimension is; the point of the class is that the estimation rate a statement achieves need not carry it.