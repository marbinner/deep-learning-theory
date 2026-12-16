---
type: result
summary: "Every countable collection of languages has a consistent generator whose generation error decays at rate e^{-n}, and for non-trivial collections no generator can do better than e^{-n}."
rigor: proved
kind: theorem
provenance: published
source: "[[kalavasis2024limits]]"
locator: "Theorem 3.2"
assumes: ["[[Statistical language generation (definition)]]"]
shows: ["[[Consistency of a generating algorithm (definition)]]"]
uses: ["[[Non-trivial collection for generation (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

For every countable collection $\mathcal{C}$ of languages in the [[Statistical language generation (definition)|statistical language generation]] setting, there is a generating algorithm that is [[Consistency of a generating algorithm (definition)|consistent]] with generation error decaying at rate $\mathrm{e}^{-n}$: for every valid distribution there are constants $c>0$ and $A>0$ such that $\mathbb{E}[\mathrm{gen\_er}(\mathcal{G}_n)]\le A\,\mathrm{e}^{-c n}$. Conversely, for every collection $\mathcal{C}$ that is [[Non-trivial collection for generation (definition)|non-trivial for generation]], no generating algorithm can achieve a rate faster than $\mathrm{e}^{-n}$.

```quote
#### Theorem 3.2 (Rates for Generation) .

For every countable collection of languages $\euscr{L}$ there exists a generating algorithm that generates from $\euscr{L}$ at rate $e^{-n}.$ Conversely, for every collection of languages that is non-trivial for generation (Definition 18), no generating algorithm can achieve rate faster than $e^{-n}.$
```

> [!notation]
> - $c$ — a positive constant that may depend on the valid distribution in the exponential rate.
> - $A$ — a positive constant that may depend on the valid distribution in the exponential rate.

## Remarks

The source works in the universal rates framework: the constants $c$ and $A$ may depend on the valid distribution $\mathcal{P}$, while the rate function $R(n)=\mathrm{e}^{-n}$ is uniform over all valid distributions. The proof shows that the online algorithm of [[kleinberg2024language]] directly enjoys this exponential rate in the statistical setting, without boosting (Section 5.2). For collections that are trivial for generation, the source shows that generation is possible after a constant number of samples and no matching lower bound applies (Section 5.2.1).
