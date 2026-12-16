---
type: assumption
summary: "There is a non-empty subset of coordinates on which the restricted ground-truth dictionary is incoherent with coherence at most a constant over two k minus one."
axis: data
source: "[[chidambaram2023hiding]]"
locator: "Assumption 3.5"
review: draft
---

There exists a non-empty mask $M \subset [d]$ such that the restricted ground-truth dictionary $P_M A$ is $\mu$-incoherent with

$$\mu \le \frac{C}{2k-1}$$

for a universal constant $C < 1$.

```quote
Let $A\in\mathbb{R}^{d\times p}$ be an arbitrary matrix such that there exists an $M\subset[d]$ with $P_{M}A$ being $\mu$-incoherent with $\mu\leq C/(2k-1)$ for a universal constant $C<1$.
```

> [!notation]
> - $A$ — the ground-truth dictionary.
> - $M$ — a non-empty subset of the coordinates $[d]$, the unmasked (visible) coordinates used for decoding.
> - $P_M$ — the restriction operator selecting the coordinates in $M$.
> - $\mu$ — the coherence of the restricted dictionary $P_M A$.
> - $C$ — a universal constant strictly below one.
> - $N$ — the number of ground-truth atoms.

## Remarks

- Incoherence of $P_M A$ is a condition on the visible (unmasked) part of the measurements from which the code is decoded in the masked sparse coding objective.
- The source notes that matrices with i.i.d. subgaussian entries satisfy this condition as long as the mask has at least a constant multiple of $k$ times a polylogarithmic factor in the number of atoms (Remark 3.7 of [[chidambaram2023hiding]]).
