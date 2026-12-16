---
type: result
summary: In the nested-feature sparse autoencoder experiment, doubling dictionary size from 256 to 512 is the strongest lever on feature alignment and the only setting that produces splits.
rigor: empirical
provenance: published
source: "[[plascencia2026diffuse]]"
locator: "Section 5, Dictionary size is the strongest lever"
shows: ["[[Feature splitting]]"]
assumes: ["[[Nested random features in a sparse autoencoder]]", "[[Gaussian decoder initialization in the nested-feature experiment]]", "[[Full-batch Adam with decoder renormalization]]", "[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In the nested-feature experiment, at fixed nesting fraction $\gamma=0.5$ and penalty $\lambda=10^{-3}$, doubling the dictionary size $M$ from 256 to 512 raises the matched-feature fraction from 0.001 to 0.036 and the median best cosine similarity from 0.572 to 0.712, a larger effect than any change in $\lambda$ or $\gamma$ measured in the grid. $M=512$ is also the only dictionary size that produces [[Feature splitting|splits]], in 5 of 20 runs.

```quote
At identical $(\gamma,\lambda)=(0.5,10^{-3})$, doubling $M$ from 256 to 512 raises the matched-feature fraction from $0.001$ to $0.036$ and the median cosine from $0.572$ to $0.712$, a larger effect than any $\lambda$ or $\gamma$ change measured. $M=512$ is also the only setting producing splits (5 of 20 runs).
```

## Method

The source compares the ten canonical $(\gamma,\lambda,M)$ cells, each with 20 initializations under [[Full-batch Adam with decoder renormalization|full-batch Adam]], and fits a companion 165-cell grid over all eleven nesting fractions, five penalties and three dictionary sizes $M \in \{128,256,512\}$ under minibatch Adam. The matched-feature fraction is the fraction of the 256 true features whose best-aligned learned atom reaches cosine similarity at least 0.95. A feature counts as split when at least two live atoms align with it at cosine at least 0.95, and an atom is live if it activates above $10^{-8}$ on at least one evaluation sample.

## Remarks

The canonical comparison holds nesting and penalty fixed; the effect of dictionary size is still smaller in absolute terms than a full recovery, since the matched-feature fraction reaches only 0.036 and the median cosine stays at 0.712, far from the 0.95 recovery threshold. The companion grid confirms that splits appear only at $M=512$, in 34 cells and at most 30% of runs, and that matched-feature fractions peak at 0.046. The $M=128$ fits cannot recover the 256 true features because the dictionary is smaller than the number of features. The source reports the $(\gamma,\lambda,M)$ trend across its measured grid, not a general scaling law for larger dictionaries.
