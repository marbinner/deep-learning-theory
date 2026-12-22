---
type: assumption
summary: "The label is a locally Lipschitz function of a fixed number of projections of the input and of noise, and at least one of these directions is hard."
axis: target
source: "[[montanari2026phase]]"
locator: "Section 2.1, Assumption 1"
uses: ["[[Hard subspace of a multi-index target]]"]
review: draft
---

The label is $y = h(z, \varepsilon)$, where $z$ holds the projections of the input on a fixed number of orthonormal directions, $\varepsilon$ is independent noise and $h$ is locally Lipschitz. The [[Hard subspace of a multi-index target|hard subspace]] of this target has dimension at least one.

```quote
$h(\cdot)$ is locally Lipschitz continuous.
[...]
The hard subspace has dimension at least one.
```

> [!notation]
> - $z$ — the vector of the projections of the input on the directions of the target.
> - $h$ — the function that gives the label from the projections and the noise.
> - $\varepsilon$ — the label noise.

## Remarks

- Phase retrieval without noise, in which the label is the square of one projection, meets the condition. Its only direction is hard.
