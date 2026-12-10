---
type: assumption
summary: The stored patterns of a modern Hopfield network are continuous vectors of bounded norm in $\mathbb{R}^d$, taken on a sphere in the capacity theorem; the state is a continuous vector whose norm the energy keeps finite.
axis: data
models: ["[[Hopfield network]]"]
source: "[[ramsauer2020hopfield]]"
locator: "Section 2"
review: draft
---

The $N$ stored patterns $x_1, \dots, x_N$ of a modern Hopfield network are **continuous patterns on a sphere**: each is a vector in $\mathbb{R}^d$ of norm at most $M$, the largest norm among the patterns, $M = \max_i \lVert x_i \rVert$, and the state $\xi$ is a vector in $\mathbb{R}^d$ whose norm the quadratic term of the energy keeps finite. The capacity theorem of [[ramsauer2020hopfield]] takes the patterns to lie on a sphere of radius $M = r\sqrt{d-1}$ with $r$ fixed and the patterns drawn at random on it.

> [!notation]
> - $N$ — the number of stored patterns of a modern Hopfield network, which the state $\xi$ and the patterns $x_1, \dots, x_N$ are drawn from.
> - $M$ — the largest pattern norm, $M = \max_i \lVert x_i \rVert$: the radius of the sphere on which the stored patterns lie in the capacity theorem.
> - $r$ — the scale of the radius of the sphere on which the patterns are drawn in the capacity theorem: the radius is $M = r\sqrt{d-1}$, for a fixed $r$. The source writes `K`.
> - $\xi$ — the state of a modern Hopfield network: the query pattern presented to the network, a continuous vector in $\mathbb{R}^d$.

```quote
We have $N$ stored (key) patterns $\bm{x}_{i}\in\mathbb{R}^{d}$ represented by the matrix $\bm{X}=\left(\bm{x}_{1},\ldots,\bm{x}_{N}\right)$ with the largest pattern $M=\max_{i}{{\left\|\bm{x}_{i}\right\|}}$. The state (query) pattern is $\bm{\xi}\in\mathbb{R}^{d}$. [...] As with classical Hopfield networks, we consider patterns on the sphere, i.e. patterns with a fixed norm. For randomly chosen patterns, the number of patterns that can be stored is exponential in the dimension $d$ of the space of the patterns ($\bm{x}_{i}\in\mathbb{R}^{d}$).
```

## Remarks

- The source states the continuous-state model for patterns on a sphere, and its exponential-capacity theorem is for patterns chosen at random on a sphere of radius $M = r\sqrt{d-1}$ ([[ramsauer2020hopfield]], Theorem 3 and Appendix A.1.6.1).
- The classical Hopfield network has binary states and needs no such condition, its states having fixed length; the source adds the quadratic term of its energy to keep the norm of a continuous state finite ([[ramsauer2020hopfield]], Section 2).
- A binary state is a special case: the states of [[krotov2016dense]] are $\pm 1$, hence on a sphere of radius $\sqrt{N}$.