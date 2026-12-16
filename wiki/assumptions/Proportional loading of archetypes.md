---
type: assumption
summary: The number of neurons and the number of archetypes grow together so that the loading rate, archetypes per neuron, stays constant in the limit.
axis: regime
models: ["[[Hopfield network]]"]
source: "[[stojnic2026capacity]]"
locator: "Section 2, Eq. (25) and Section 3"
review: draft
---

In the **proportional loading regime**, the number of neurons $N$ tends to infinity while the number of archetypes $A$ grows in proportion to it, so that the loading rate

$$\alpha = \lim_{N \to \infty} \frac{A}{N}$$

stays constant, with the number of correlated examples $M$ per archetype and the correlation parameter $r$ held fixed.

> [!notation]
> - $N$ — the number of neurons of the network, and the length of each pattern.
> - $A$ — the number of archetype patterns.
> - $\alpha$ — the loading rate: the limiting ratio of the number of archetypes to the number of neurons.
> - $M$ — the number of example patterns associated with each archetype.
> - $r$ — the correlation parameter between an archetype and its examples, $0 \le r \le 1$.

```quote
For concreteness and easiness of writing, we take without loss of generality $\bar{{\bf g}}^{(1)}=\frac{{\bf 1}}{\sqrt{n}}$ as the targeted archetype pattern. Analogously to the AGS considerations from [6], one can define the capacity of the dynamics (4) as the largest $\alpha\triangleq\lim_{n\rightarrow\infty}\frac{m}{n}$ such that for some (small) $\delta>0$
```

## Remarks

- The source's numerical comparison of the first-level estimate with simulations uses the full-rank regime $\alpha M = 2$ at $N = 1000$ (Section 3.3 of the source).
- We write the number of archetypes as $A$ and the number of neurons as $N$, where the source writes `m` and `n`.
