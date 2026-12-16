---
type: assumption
summary: In each cell, 20 independently seeded models initialize normalized Gaussian decoder columns, set encoder weights to the decoder transpose at initialization only, start encoder bias at zero, then untie encoder and decoder.
axis: initialization
source: "[[plascencia2026diffuse]]"
locator: "Section 3, Model and training"
review: draft
---

In each cell of the nested-feature sparse autoencoder experiment, twenty independently seeded models are trained. In each model, the decoder columns are initialized from independent standard Gaussian draws in 64 dimensions, normalized to unit length, the encoder weights are initialized as the transpose of the decoder at initialization only, the encoder bias starts at zero, and the encoder and decoder are untied thereafter. The twenty models share the fixed training and evaluation datasets for their cell but have independent parameter seeds.

```quote
Twenty independently seeded models are trained per cell: decoder columns are initialized from independent $\mathcal{N}(0,I_{64})$ draws normalized to unit length (drawn in float64 on CPU and cast, so initialization is device- and dtype-independent), $\Psi^{\top}$. at initialization only, and $b=0$; encoder and decoder are untied thereafter.
```

## Remarks

The source states that the draws are made in float64 on CPU and cast so that initialization is device- and dtype-independent. The companion 165-cell grid uses the same initialization scheme with minibatch Adam. This condition fixes only the initialization; the training algorithm is [[Full-batch Adam with decoder renormalization]] for the canonical cells.
