---
type: definition
kind: property
summary: A language model is calibrated to the fact distribution when the probability it gives each factoid equals the average probability of the factoids it gives that same probability.
source: "[[kalai2024calibrated]]"
locator: "Definition 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\rho$ and $q$ be two distributions over the factoids. Read in the context of this wiki, $\rho$ is the distribution over factoids of documents drawn from the language distribution (the distribution of the factoid of a document of the world) and $q$ the distribution over factoids of the documents a language model generates (that of a document it generates); the definition itself is about any two distributions. A partition $\Pi$ of the [[Hallucination|factoids]] $\mathcal{Z}$ groups them into blocks, and the coarsening $\rho^{\Pi}$ gives every factoid in a block $A \in \Pi$ the average probability of the block, $\rho(A)/|A|$. The model is **calibrated** to $\rho$ when $q = \rho^{\Pi}$ for some partition $\Pi$: the probability it gives a factoid is the average probability, under $\rho$, of the factoids to which it gives the same probability.

```quote
For partition $\Pi\in{\mathcal{P}}(Y)$ and ${\mathcal{D}}\in\Delta(Y)$, ${\mathcal{D}}^{\Pi}\in\Delta(Y)$ is the $\Pi$-coarsening of ${\mathcal{D}}$ if, [...] Distribution $g$ is said to be calibrated to $p$ if $g=p^{\Pi}$ for some partition $\Pi$.
```

> [!notation]
> - $\rho$ — the fact distribution: the distribution over factoids of the documents drawn from the language distribution, i.e. the factoid of a document of the world.
> - $q$ — the generated fact distribution: the distribution over factoids of the documents a language model generates, i.e. the factoid of a document it generates.
> - $\Pi$ — a partition of the set of factoids.
> - $A$ — a block of a partition of the factoids.

## Remarks

- This is calibration of the pieces of information a model generates, not of its token probabilities. The source argues that token-level calibration says little about factuality, since there are many ways to describe one fact, and that a trigram model can be token-calibrated while mostly generating gibberish.
- The definition applies to any two distributions over a finite set of factoids, and the source uses it with $\rho$ as the distribution of the world and $q$ as the model's.
- A model that gives every factoid the same probability is calibrated whatever the world is; so is a model that reproduces $\rho$ exactly. Calibration alone does not make a model useful, which is why the results of this topic bound the hallucination rate rather than only requiring calibration.
