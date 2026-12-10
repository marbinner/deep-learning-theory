---
type: definition
kind: quantity
summary: The distance between the point that one update of a Hopfield network reaches from a query and the stored pattern the query is to retrieve.
source: "[[ramsauer2021hopfield]]"
locator: "Definition 1"
review: draft
---

The **retrieval error** of a stored pattern $\omega_\mu$ of a [[Modern Hopfield network|modern Hopfield network]] is the distance between the point $\tilde{\omega}_\mu$ that one update of the state reaches and the pattern itself, $\lVert \tilde{\omega}_\mu - \omega_\mu \rVert$. A pattern is retrieved to within $\varepsilon$ when an update from a query in its basin gives a point at least $\varepsilon$-close to the fixed point near the pattern; the retrieval error is measured against the pattern rather than against that fixed point, so it includes the offset between the two.

```quote
We say $\bm{x}_{i}$ is retrieved for a given $\epsilon$ if iteration (update rule) Eq. (3) gives a point $\tilde{\bm{x}}_{i}$ that is at least $\epsilon$-close to the single fixed point $\bm{x}_{i}^{*}\in\mathrm{S}_{i}$. The retrieval error is ${{\left\|\tilde{\bm{x}}_{i}-\bm{x}_{i}\right\|}}$.
```

> [!notation]
> - $\tilde{\omega}_\mu$ — the point that one update of the state reaches, for the pattern $\omega_\mu$.
> - $\varepsilon$ — the accuracy to which a pattern is retrieved.

## Remarks

- The definition is [[ramsauer2021hopfield|Ramsauer et al.'s]] Definition 1 for the modern Hopfield network, stated there together with the spheres around the patterns; this note keeps the quantity and leaves the spheres to the definition of the model.
- The error is a distance in the pattern space of the modern Hopfield network, so it has the units of a pattern and is compared with the largest pattern norm and not with a dimensionless loss.
- The source's Theorem 5 bounds this quantity in terms of the separation of the pattern from the others, and the bound is the statement of [[One update of a modern Hopfield network retrieves a well-separated pattern with exponentially small error]].
- The source writes `x_i` for a pattern and `x̃_i` for the point one update reaches; this note writes $\omega_\mu$ and $\tilde{\omega}_\mu$, as the modern Hopfield network does.
