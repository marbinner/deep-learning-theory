---
type: result
summary: 'One update of a modern Hopfield network leaves a nearby state within $\lVert \mathrm{J}^m \rVert_2$ of the fixed point near a well separated pattern; the retrieval error and the shift of the memory are exponentially small in the separation.'
rigor: proved
kind: theorem
provenance: published
source: "[[ramsauer2020hopfield]]"
locator: "Theorems 4 and 5"
assumes: ["[[Stored patterns separated]]", "[[Modern Hopfield update]]"]
independent-of: [target, architecture, initialization, objective]
models: ["[[Hopfield network]]"]
review: draft
---

Let $\xi$ be a state of a modern Hopfield network with $N$ stored patterns, the largest pattern norm $M$, inverse temperature $\beta > 0$, and separation $\Delta_i > 0$ of the stored pattern $x_i$ from the others, and let $x_i^\star$ be the fixed point of the update near $x_i$. Then after one update the distance of the state to that fixed point is bounded by

$$\lVert u(\xi) - x_i^\star \rVert \le \lVert \mathrm{J}^m \rVert_2 \, \lVert \xi - x_i^\star \rVert ,$$

where $\mathrm{J} = \frac{\partial u}{\partial \xi}$ is the Jacobian of the update and $\mathrm{J}^m$ its value at some point between $\xi$ and $x_i^\star$, and

$$\lVert \mathrm{J}^m \rVert_2 \le 2 \beta N M^2 (N-1) \exp\bigl( -\beta \bigl( \Delta_i - 2 \max\{\lVert \xi - x_i \rVert, \lVert x_i^\star - x_i \rVert \} M \bigr) \bigr) .$$

For given $\varepsilon$ and sufficiently large $\Delta_i$, the state after one update is within $\varepsilon$ of the fixed point: retrieval with one update. The retrieval error itself is bounded by

$$\lVert u(\xi) - x_i \rVert \le 2 (N-1) M \exp\bigl( -\beta \bigl( \Delta_i - 2 \max\{\lVert \xi - x_i \rVert, \lVert x_i^\star - x_i \rVert \} M \bigr) \bigr) ,$$

and when $\lVert x_i - x_i^\star \rVert \le \frac{1}{2\beta M}$ together with $\lVert x_i - \xi \rVert \le \frac{1}{2\beta M}$, the stored pattern lies within

$$\lVert x_i - x_i^\star \rVert \le 2\,\mathrm{e}\,(N-1)\,M\, \exp(-\beta \Delta_i)$$

of its own fixed point — the shift of the memory, exponentially small in the separation $\Delta_i$.

> [!notation]
> - $N$ — the number of stored patterns of a modern Hopfield network.
> - $M$ — the largest pattern norm, $M = \max_i \lVert x_i \rVert$: the scale of the stored patterns, which the bounds and the two conditions are stated in terms of.
> - $\xi$ — the state of a modern Hopfield network: the query pattern presented to the network, a continuous vector.
> - $\varepsilon$ — a given distance: for any $\varepsilon > 0$ and a sufficiently large separation, one update leaves the state within $\varepsilon$ of the fixed point.
> - $u$ — the update map of a modern Hopfield network: $u(\xi) = X\,\mathrm{softmax}(\beta X^\top \xi)$, the new state after one update. The source writes `f`.
> - $\mathrm{J}$ — the Jacobian of the update rule of a modern Hopfield network, $\mathrm{J} = \frac{\partial u}{\partial \xi}$; $\mathrm{J}^m$ its value at the point $\xi^m$ of the mean value theorem.
> - $x_i^\star$ — the fixed point of the modern Hopfield update near the stored pattern $x_i$: the point to which the states of the basin of $x_i$ converge.

```quote
The update rule retrieves patterns with one update for well separated patterns, that is, patterns with large $\Delta_{i}$. [...] With query $\bm{\xi}$, after one update the distance of the new point $f(\bm{\xi})$ to the fixed point $\bm{x}_{i}^{*}$ is exponentially small in the separation $\Delta_{i}$. [...] The retrieval error ${{\left\|f(\bm{\xi})\ -\ \bm{x}_{i}\right\|}}$ of pattern $\bm{x}_{i}$ is bounded by [...] and for ${{\left\|\bm{x}_{i}-\bm{x}_{i}^{*}\right\|}}\leqslant\frac{1}{2\ \beta\ M}$ together with ${{\left\|\bm{x}_{i}-\bm{\xi}\right\|}}\leqslant\frac{1}{2\ \beta\ M}$ by ${{\left\|\bm{x}_{i}\ -\ \bm{x}_{i}^{*}\right\|}}\ \leqslant\ 2\ e\ (N-1)\ M\ \exp(-\ \beta\ \Delta_{i})\ .$
```

## Proof

In [[ramsauer2020hopfield]], Theorems 4 and 5, proved in Appendix A.1.6.2 as Theorems A8 and A9: the Jacobian of the update is bounded through the Jacobian of the softmax, and the mean value theorem gives the bound Eq. (6) on the distance of the new state to the fixed point; Theorem 5 bounds the retrieval error Eq. (8), and under the two conditions on the distances it gives the bound Eq. (9) on the shift of the memory.

## Remarks

- The bound is for one update, which is what makes the network usable as a layer of a deep network: layers are activated once ([[ramsauer2020hopfield]], Section 2).
- The source keeps two different quantities apart: the distance of the *state* to the fixed point after one update, bounded through the Jacobian by Eq. (6), and the retrieval error $\lVert f(\xi) - x_i \rVert$ of Eq. (8), the distance of the new state to the *stored pattern* $x_i$; Eq. (9) is a third quantity, the distance of the stored pattern from its own fixed point, the shift of the memory. All three are exponentially small in the separation.
- The two conditions $\lVert x_i - x_i^\star \rVert \le \frac{1}{2\beta M}$ and $\lVert x_i - \xi \rVert \le \frac{1}{2\beta M}$ say that the state starts close enough to the pattern for the contraction to hold; the theorem does not say from how far a state converges.
- The theorem and the capacity theorem of [[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]] trade off through the separation: small separation gives high capacity but slower convergence and larger retrieval error (Appendix A.1.6 of the source).