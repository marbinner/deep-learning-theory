---
type: result
kind: theorem
rigor: proved
provenance: published
source: "[[ramsauer2021hopfield]]"
locator: "Theorem 5"
summary: A single update of a modern Hopfield network comes within a distance of a stored pattern that falls exponentially with the separation of that pattern from the others.
assumes: ["[[Modern Hopfield network]]"]
independent-of: [data, target, objective, initialization, regime]
quantity: ["[[Retrieval error]]"]
models: ["[[Hopfield network]]"]
review: draft
---

Let $\omega_\mu$ be a stored pattern of a [[Modern Hopfield network|modern Hopfield network]], let $\Delta_\mu = \omega_\mu^\top \omega_\mu - \max_{j \ne \mu} \omega_\mu^\top \omega_j$ be its separation from the other patterns, and let $\omega_\mu^\star$ be the fixed point of the update near it. One update of the state from a query $q$ gives a point $q^{\text{new}}$ whose [[Retrieval error|retrieval error]] obeys

$$\lVert q^{\text{new}} - \omega_\mu \rVert \le 2(P-1)\exp\!\Bigl(-\beta\bigl(\Delta_\mu - 2M\max\{\lVert q - \omega_\mu \rVert, \lVert \omega_\mu^\star - \omega_\mu \rVert\}\bigr)\Bigr)M,$$

and when $\lVert \omega_\mu - \omega_\mu^\star \rVert \le 1/(2\beta M)$ together with $\lVert \omega_\mu - q \rVert \le 1/(2\beta M)$, the distance from the pattern to its fixed point obeys

$$\lVert \omega_\mu - \omega_\mu^\star \rVert \le 2\mathrm{e}\,(P-1)\,M\,\exp(-\beta\,\Delta_\mu).$$

The retrieval error therefore falls exponentially in the separation $\Delta_\mu$: a pattern that is far from the others in inner product is retrieved by one update to within any given accuracy, and the accuracy improves as the inverse temperature grows.

```quote
The retrieval error ${{\left\|f(\bm{\xi})\ -\ \bm{x}_{i}\right\|}}$ of pattern $\bm{x}_{i}$ is bounded by [...] and for ${{\left\|\bm{x}_{i}-\bm{x}_{i}^{*}\right\|}}\leqslant\frac{1}{2\ \beta\ M}$ together with ${{\left\|\bm{x}_{i}-\bm{\xi}\right\|}}\leqslant\frac{1}{2\ \beta\ M}$ by [...]
```

> [!notation]
> - $\Delta_\mu$ — the separation of a stored pattern: the amount by which its inner product with itself exceeds its largest inner product with another pattern.
> - $\omega_\mu^\star$ — the fixed point of the update near the stored pattern $\omega_\mu$.

## Proof

In [[ramsauer2021hopfield]], Theorem 5, proved in its appendix as Theorem A9. The bound is obtained from the mean value theorem for the update, whose Jacobian is bounded by $2\beta P M^2 (P-1)\exp(-\beta(\Delta_\mu - 2M\max\{\lVert q - \omega_\mu \rVert, \lVert \omega_\mu^\star - \omega_\mu\rVert\}))$, which is the source's Theorem 4 and Eq. (7); substituting that bound into the mean value form gives Eq. (8), and the second inequality is the case in which the query and the fixed point are close enough to the pattern that the exponential can be evaluated at $\Delta_\mu$ alone.

## Remarks

- The bound is stated for any set of patterns and any query; what the separation buys is the size of the right-hand side. It is not a condition on the data, so the theorem holds whatever the patterns are, and the statement is strongest for well-separated ones.
- The factor $P-1$ in front is the number of other patterns, so the exponential gain in $\Delta_\mu$ has to beat a logarithmic dependence on the number of patterns for the bound to be small. The source reads this as the statement that one update retrieves a pattern when it is well separated, and random patterns on a sphere are the case in which its capacity theorem proves that patterns are stored.
- The source writes `ξ` for the state, `x_i` for a pattern and `N` for the number of patterns; this note writes $q$, $\omega_\mu$ and $P$, as in the modern Hopfield network.
- The second inequality bounds the distance from the pattern to its fixed point, not the retrieval error itself; the first is the one that bounds the retrieval error, and the source states both under the name of Theorem 5.
