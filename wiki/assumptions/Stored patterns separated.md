---
type: assumption
summary: Every stored pattern is separated from every other by a positive margin in its inner products; the retrieval and storage theorems need the stronger bound Eq. (300) for the basins to be disjoint.
axis: data
models: ["[[Hopfield network]]"]
source: "[[ramsauer2020hopfield]]"
locator: "Eq. (5)"
review: draft
---

The $N$ stored patterns $x_1, \dots, x_N \in \mathbb{R}^d$ of a modern Hopfield network are **separated**: each pattern has a positive separation from the others,

$$\Delta_i = \min_{j \ne i}\left( x_i^\top x_i - x_i^\top x_j \right) = x_i^\top x_i - \max_{j \ne i} x_i^\top x_j > 0 ,$$

the inner product of a pattern with itself minus its largest inner product with another pattern. When the patterns have equal norm this is half the smallest squared distance between two patterns, $\Delta_i = \frac{1}{2} \min_{j \ne i} \lVert x_i - x_j \rVert^2$.

> [!notation]
> - $N$ — the number of stored patterns of a modern Hopfield network.
> - $M$ — the largest pattern norm, $M = \max_i \lVert x_i \rVert$: the scale of the stored patterns, which the sphere of radius $\frac{1}{\beta N M}$ around each pattern is set by.
> - $\beta$ — the inverse temperature of a modern Hopfield network: the scale of the scores in the softmax of the update, and the sharpness of the interaction between patterns.
> - $\Delta_i$ — the separation of stored pattern $i$: its self-inner product minus its largest inner product with another stored pattern.

```quote
For pattern $\bm{x}_{i}$ we define its separation $\Delta_{i}$ to other patterns by: $\Delta_{i}\ :=\ \min_{j,j\not=i}\left(\bm{x}_{i}^{T}\bm{x}_{i}\ -\ \bm{x}_{i}^{T}\bm{x}_{j}\right)\ =\ \bm{x}_{i}^{T}\bm{x}_{i}\ -\ \max_{j,j\not=i}\bm{x}_{i}^{T}\bm{x}_{j}\ .$ The update rule retrieves patterns with one update for well separated patterns, that is, patterns with large $\Delta_{i}$.
```

## Remarks

- The source proves its one-step retrieval bound in terms of $\Delta_i$ ([[ramsauer2020hopfield]], Theorems 4 and 5) and its storage-capacity theorem under the stronger requirement that each $\Delta_i$ exceeds a bound that grows with $\beta$, $N$ and $M$ (Eq. (300) of the source, [[ramsauer2020hopfield]], Appendix A.1.6).
- The source writes the condition for patterns on a sphere; with equal norms the separation is the squared distance between patterns, and the capacity theorem's separation bound is what makes the basins around the patterns disjoint.
- A weaker condition, positive separation with no lower bound, is what the definition of a stored pattern states: each pattern has a single fixed point in its sphere to which every point of the sphere converges, and the spheres are disjoint ([[ramsauer2020hopfield]], Definition 1); the condition that makes this hold is the separation bound Eq. (300) (Lemma A7).