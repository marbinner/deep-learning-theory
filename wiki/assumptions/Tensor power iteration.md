---
type: assumption
summary: "The estimate is built by the recursion that multiplies the current vector by the observed tensor along every index and renormalizes, started from a given vector."
axis: algorithm
source: "[[montanari2014statistical]]"
locator: "Section 4.1, the recursion labelled Power Iteration"
models: ["[[Tensor PCA]]"]
review: draft
---

The estimate of the planted vector is the sequence $v^0, v^1, \dots$ of unit vectors defined by

$$v^{0} = \frac{v^{\mathrm{init}}}{\lVert v^{\mathrm{init}} \rVert},
\qquad
v^{t+1} = \frac{T(v^{t})}{\lVert T(v^{t}) \rVert},$$

where $v^{\mathrm{init}}$ is a given starting vector in $\mathbb{R}^d$ and $T(v)$ is the vector whose $i$-th entry is $\sum_{i_2 \dots i_k} T_{i\,i_2 \dots i_k}\, v_{i_2} \cdots v_{i_k}$, the observed tensor contracted with $v$ on all but one index. The source calls the recursion the simplest iterative approach to the problem: it multiplies the current vector by the observed tensor and renormalizes.

```quote
The simplest iterative approach is defined by the following recursion [...] $\mathbf{v}^{0}=\frac{{\mathbf{y}}}{\|{\mathbf{y}}\|_{2}}~~,\quad\text{and}\quad\mathbf{v}^{t+1}=\frac{\mathbf{X}\{\mathbf{v}^{t}\}}{\|\mathbf{X}\{\mathbf{v}^{t}\}\|_{2}}~~.$
```

> [!notation]
> - $T$ — the observed tensor of the spiked tensor model.
> - $v^{\mathrm{init}}$ — the vector that starts tensor power iteration, normalized to a unit vector.

## Remarks

- The source writes the iteration with `X` for the observed tensor, `y` for the starting vector and `v^0 = y/‖y‖`; this note writes $T$, $v^{\mathrm{init}}$ and $v^0$.
- This is the algorithm that [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]] bounds, and the algorithm whose behaviour the source compares with tensor unfolding in its Section 6. [[Approximate message passing on a spiked tensor]] differs from it by a memory term built from the two previous iterates, which the source's Section 5 says approximately cancels the dependence of the iterate on the noise tensor.
- The recursion says nothing about where $v^{\mathrm{init}}$ comes from; the source's two cases are a uniform random vector on the sphere and a side information vector, and the condition on the starting correlation is [[Initial correlation of a power iteration start]].