---
type: assumption
axis: data
summary: The patterns stored in a modern Hopfield network all have the same norm and are chosen at random on the sphere of that radius.
source: "[[ramsauer2021hopfield]]"
locator: "Section 2"
review: draft
---

The stored patterns $\omega_1, \dots, \omega_P$ of a [[Modern Hopfield network|modern Hopfield network]] all have the same norm and lie on a sphere, and they are chosen at random on that sphere rather than being given. The capacity bound of [[ramsauer2021hopfield]] is stated in this setting; the retrieval bound of its Theorem 5 is not restricted to it.

```quote
As with classical Hopfield networks, we consider patterns on the sphere, i.e. patterns with a fixed norm. For randomly chosen patterns, the number of patterns that can be stored is exponential in the dimension $d$ of the space of the patterns ($\bm{x}_{i}\in\mathbb{R}^{d}$).
```

## Remarks

- The source introduces the condition as the analogue of the binary patterns of a classical Hopfield network, which all have the same length $\pm 1$ entry by entry. The radius matters to the bounds: the capacity is stated per radius, and the same network holds more patterns when the patterns are longer.
- The condition fixes the data and not the update: the energy, the inverse temperature and the state are those of the modern Hopfield network.
