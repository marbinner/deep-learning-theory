---
type: assumption
summary: The state of a modern Hopfield network is updated by the update rule of Ramsauer et al., a softmax-weighted sum of the stored patterns, which descends the log-sum-exp energy.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[ramsauer2020hopfield]]"
locator: "Eq. (3)"
review: draft
---

The state $\xi$ of a modern Hopfield network with stored patterns $x_1, \dots, x_N \in \mathbb{R}^d$ and inverse temperature $\beta > 0$ is updated by the **modern Hopfield update**,

$$\xi^{\text{new}} = u(\xi) = X\,\mathrm{softmax}(\beta X^\top \xi) ,$$

where $X = (x_1, \dots, x_N)$ collects the stored patterns as columns and $\mathrm{softmax}$ is taken over the patterns. The update is the concave-convex procedure for the energy $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$, a sum of the convex quadratic term and the concave log-sum-exp, and its energy converges globally; the limit points of the iteration are stationary points of that energy ([[ramsauer2020hopfield]], Theorems 1 and 2), and the sequence itself converges when the set of stationary points at the limit energy is finite.

> [!notation]
> - $N$ — the number of stored patterns of a modern Hopfield network: the number of columns of $X$.
> - $M$ — the largest pattern norm, $M = \max_i \lVert x_i \rVert$: the scale of the stored patterns, and the bound the theorems state the retrieval conditions in terms of.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases. Here $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$.
> - $\xi$ — the state of a modern Hopfield network: the query pattern presented to the network, a continuous vector in $\mathbb{R}^d$.
> - $\mathrm{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $\mathrm{lse}$ — the log-sum-exp of a vector of scores at inverse temperature $\beta$: $\mathrm{lse}(\beta, x) = \beta^{-1} \log \sum_i \exp(\beta x_i)$.
> - $\beta$ — the inverse temperature of a modern Hopfield network: the scale of the scores in the softmax of the update, and the sharpness of the interaction between patterns.
> - $u$ — the update map of a modern Hopfield network: $u(\xi) = X\,\mathrm{softmax}(\beta X^\top \xi)$, the new state after one update. The source writes `f`.

The stored patterns $x_1, \dots, x_N$ and their matrix $X$ are written with the wiki's symbols for inputs and the input matrix, because each stored pattern is an input that the network reads; the dimension $d$ of the associative space is the wiki's input dimension.

```quote
We define the novel energy function $\mathrm{E}$ as $\mathrm{E}\ =\ -\ \mathrm{lse}(\beta,\bm{X}^{T}\bm{\xi})\ +\ \frac{1}{2}\bm{\xi}^{T}\bm{\xi}\ +\ \beta^{-1}\log N\ +\ \frac{1}{2}M^{2}\ .$ [...] Using $\bm{p}=\mathrm{softmax}(\beta\bm{X}^{T}\bm{\xi})$, we define a novel update rule (see Fig. 1): $\bm{\xi}^{\mathrm{new}}\ =\ f(\bm{\xi})\ =\ \bm{X}\bm{p}\ =\ \bm{X}\mathrm{softmax}(\beta\bm{X}^{T}\bm{\xi})\ .$
```

## Remarks

- The source states the update rule as Eq. (3) and proves its global convergence in energy as Theorem 1, by showing the update is the concave-convex procedure for the energy, a sum of the convex $\frac{1}{2}\xi^\top\xi$ and the concave $-\mathrm{lse}$; Theorem 2 adds that all limit points are stationary points and that the sequence converges when the set of stationary points at the limit energy is finite ([[ramsauer2020hopfield]], Section 2).
- The energy in the source keeps the constants $\beta^{-1}\log N$ and $\frac{1}{2}M^2$; they do not change the update, and the definition of the modern Hopfield network states the energy without them.
- The same update, with $\beta = 1/\sqrt{d_k}$ and the stored patterns mapped through a key matrix and the state through a query matrix, is the attention mechanism of the transformer ([[ramsauer2020hopfield]], Section 2 and Appendix A.4).
- The update is one that a layer performs once, which is what makes the network usable as a layer of a deep network ([[ramsauer2020hopfield]], Section 3); a network of [[krotov2016dense]] may instead be updated many times, one unit at a time, by the asynchronous rule of [[Asynchronous sign updates]].