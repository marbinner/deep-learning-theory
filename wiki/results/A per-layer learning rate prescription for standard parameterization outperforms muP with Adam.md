---
type: result
summary: With Adam on C4-trained Transformers up to 26.8 billion parameters, the full-alignment per-layer learning rate prescription for the standard parameterization outperforms muP, a 15.3-billion model beating the largest 26.8-billion muP model.
rigor: empirical
provenance: published
source: "[[everett2024scaling]]"
locator: "Section 4.2, Table 3"
assumes: ["[[C4]]", "[[Adam]]", "[[Per-layer learning rate with alignment-general exponents]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Scaling of hyperparameters]]", "[[Maximal update parametrization]]"]
review: draft
---

On [[C4]], a decoder-only Transformer trained by [[Adam]] reaches its best eval loss at a model width of 26.8 billion parameters in the **standard parameterization with per-layer learning rates under the full-alignment assumption**: the embedding layer's learning rate scales like $O(1)$ in the width and the hidden and readout layers' learning rates like $O(1/n)$. This prescription outperforms every other combination of parameterization and learning rate prescription for Adam in the source's experiments (Table 3); and in the fair comparison of Section 4.2, a 15.3-billion-parameter model in it outperforms the largest 26.8-billion-parameter model in the maximal update parametrization with the same treatment, despite having 57% as many parameters.

```quote
For Adam, the best model is standard parameterization + per-layer “full alignment” + optimal constants, where the embedding LR scales like $O(1)$ and hidden and readout LRs scale like $O(1/n)$. [...] There, we see that standard parameterization outperforms muP and in fact substantially so: the second largest standard parameterization model with $15.3B$ parameters outperforms the largest muP model with $26.8B$ parameters despite having 57% as many parameters.
```

## Method

The source trains NanoDO decoder-only Transformers on C4 at fourteen model widths from 9.9 million to 26.8 billion parameters, batch size 256, context length 512, depth 8, 50,000 steps, no weight decay, with Adam; for each parameterization it compares global learning rates, per-layer learning rates with default constants, per-layer learning rates with constants tuned at the base width, and the no-alignment exponents, sweeping the base learning rate at each width and reporting the eval loss of the best (Section 4.2, Table 3, Section C). The full-alignment exponents for the standard parameterization are those of the source's Table 1 for Adam.

## Remarks

- The source argues that a fair comparison across the two parameterizations uses per-layer learning rates and optimal constants for both, and that the muTransfer comparison gave muP per-layer learning rates and the standard parametrization a global learning rate; the analogous comparison in this paper's experiments (muP in its third experiment against the standard parametrization in its first) does show a benefit for muP (Section 4.2).
- The result is about Adam; for SGD the eval losses are noisy and the impact of the exponents is hard to distinguish from noise, and for Adam with parameter scaling the best model found is NTK with the no-alignment exponents (Section 4.2.2).
- The mean-field parameterization's constants transfer less well above 2 billion parameters because of epsilon underflow, which the source's epsilon mitigations address (Section 4.2, Section 4.3).
- The source's largest model has a model dimension of 16,384, which it says encompasses the width of many even larger models; slower growth of activations or logits with width that the finite models do not show could still induce instability at sufficient width (Section 4.2).