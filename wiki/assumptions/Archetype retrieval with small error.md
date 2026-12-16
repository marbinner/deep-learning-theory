---
type: assumption
summary: The retrieval target is an archetype pattern that is not stored, and a state within a small Hamming distance of it counts as a successful retrieval.
axis: target
models: ["[[Hopfield network]]"]
source: "[[stojnic2026capacity]]"
locator: "Section 2.1, Eqs. (9) to (10) and Eq. (25)"
review: draft
assumes: ["[[Archetype-example correlated binary patterns]]"]
---

The **target of retrieval is an archetype pattern** $\xi^{(a)}$ of the archetype-example ensemble, which is not itself stored and does not enter the couplings. A retrieval is accepted when the local minimum reached is within a small Hamming distance from the archetype and satisfies the source's energy inequality against the archetype and the boundary of its basin (Eqs. (9) and (10)); the source defines the capacity as the largest loading rate for which there is an upper error neighborhood above $\delta$ and a smaller lower error tolerance below $\delta$ such that this inequality holds at $\delta$ and the limiting probability condition of Eq. (25) holds with probability tending to one as $N \to \infty$.

> [!notation]
> - $\delta$ — the small fraction of erroneous coordinates allowed in the retrieved binary pattern.

```quote
Within the standard Hopfield retrieval, the main idea is that (provided “sufficient pattern orthogonality”) the converging point may exactly or approximately match one of the stored patterns. [...] The same philosophy applies here as well. The difference though is that this time around the $\bar{{\bf g}}^{(i)}$ are not the patterns that one can access (it should be noted that they are not parts of ${\mathcal{G}}$ and do not participate in dynamics (4)). Instead they are the archetypes and one wonders whether these ground truth patterns can be recovered even though they can not be accessed.
```

## Remarks

- The source states the capacity through the energy inequality of Eq. (10) and the probabilistic condition of Eq. (25); the target is the archetype rather than any one stored example.
- The parameters $M$ and $r$ of the data condition control how strongly the archetype is hidden inside its $M$ examples.
