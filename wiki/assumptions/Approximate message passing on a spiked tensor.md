---
type: assumption
summary: "The estimate is built by approximate message passing on the observed tensor: each iterate multiplies the previous one by the tensor, subtracts a memory term built from the two previous iterates, and normalizes."
axis: algorithm
source: "[[montanari2014statistical]]"
locator: "Section 5, the iteration labelled AMP"
models: ["[[Tensor PCA]]"]
review: draft
---

The estimate of the planted vector is the sequence $v^0, v^1, \dots$ of vectors in $\mathbb{R}^d$ defined by

$$v^{0} = y, \qquad f(v^{-1}) = 0, \qquad
v^{t+1} = T(f(v^{t})) - \mathrm{b}_t\, f(v^{t-1}), \qquad
\mathrm{b}_t = (k-1)\, \bigl\langle f(v^{t}), f(v^{t-1}) \bigr\rangle^{\,k-2},$$

where $f(x) = x / \lVert x \rVert$ normalizes, $y$ is the vector that starts the iteration, and $T(v)$ is the tensor contracted with $v$ on all but one index, as in [[Tensor power iteration]]. The term $-\mathrm{b}_t f(v^{t-1})$ is the memory term: the source says that it approximately cancels the dependence of the iterate on the noise tensor, which is what makes the asymptotic correlation of the iterate with the planted vector computable from $y$ alone.

```quote
With the notation $f(\mathbf{x})=\mathbf{x}/\|\mathbf{x}\|_{2}$, we define the AMP iteration over vectors $\mathbf{v}^{t}\in\mathbb{R}^{n}$ by $\mathbf{v}^{0}={\mathbf{y}}$, $f(\mathbf{v}^{-1})=0$, and [...] $\mathbf{v}^{t+1}=\mathbf{X}\{f(\mathbf{v}^{t})\}-{\sf b}_{t}\,f(\mathbf{v}^{t-1})\,,$ [...] (Note that, unlike in power iteration, we normalize $\mathbf{v}^{t}$ 'before' multiplying it by $\mathbf{X}$ . This choice is equivalent but yields slightly simpler expression.)
```

> [!notation]
> - $T$ — the observed tensor of the spiked tensor model.
> - $\mathrm{b}_t$ — the memory coefficient of approximate message passing at step $t$, $(k-1)$ times the $(k-2)$-th power of the correlation of two consecutive iterates.

## Remarks

- The source writes the iteration with `X` for the observed tensor, `y` for the starting vector, `b_t` for the memory coefficient and $n$ for the dimension; this note writes $T$, $y$, $\mathrm{b}_t$ and $d$.
- The difference from [[Tensor power iteration]] is the memory term and the order of the normalization: the iterate is normalized before it is multiplied by the tensor. The source notes that the argument for the state evolution covers the first iteration of power iteration, cf. Eq. (48), and not the later ones, because the iterate depends on the noise tensor (Section 5, after Eq. (53)).
- The iteration takes the side information [[Noisy side information for a spiked tensor]] as its starting vector $y$; the source's Section 5 states no version of the algorithm that starts from a uniform random vector.