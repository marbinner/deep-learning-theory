---
type: result
summary: On the residual stream of all 18 layers of a model, a crosscoder reconstructs the activations with fewer active features per token than 18 per-layer sparse autoencoders, at the same total number of dictionary features.
rigor: empirical
provenance: published
source: "[[Lindsey et al. 2024]]"
locator: "Section 3.1"
assumes: ["[[Crosscoder]]", "[[A crosscoder reconstructs the residual stream at each layer it reads]]", "[[A crosscoder is trained with an L1 penalty on its per-layer decoder norms]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, algorithm]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

A global, acausal [[Crosscoder]] trained on the residual stream of all 18 layers of a model, compared with 18 sparse autoencoders each trained on one of those layers, gives a less redundant decomposition of the model's activations. Controlling for the total number of dictionary features across the layers, the crosscoder has a lower evaluation loss, which is the reconstruction error plus the decoder-norm-weighted sparsity penalty summed over the layers; and reconstructing the whole model's activations at a given error takes fewer active features per token with the crosscoder than with the per-layer autoencoders.

```quote
Viewed from this perspective, crosscoders provide a dramatic benefit over per-layer SAEs. By consolidating shared structure across layers, they exhibit a much less redundant (and therefore more concise) decomposition of the entire model’s activations.
```

## Method

The crosscoder reads and writes to every layer of the residual stream, and each layer's activations are normalized before training so that each contributes comparably to the loss. Both methods use the same L1 coefficient; the number of training steps and the number of features are swept, and the comparison is made at the best evaluation loss for each budget. Evaluation loss is the squared reconstruction error plus the sparsity penalty, summed over layers; the second comparison counts the number of active features across all the per-layer autoencoders against the crosscoder's. The source reports that the crosscoder is less efficient in training compute, reaching the same evaluation loss with about twice the floating-point operations at large budgets, because it must learn the shared structure that the per-layer autoencoders do not represent. It does not report the corpus, the model's training, or the initialization and optimizer of the dictionaries.

## Remarks

- The source calls its note a research update rather than a full paper, and the comparison is one 18-layer model. It says that in principle the same consolidation might be obtained by clustering the features of per-layer autoencoders after training, but that this is difficult in practice.
- The advantage is largest for the decomposition of the whole model's activations. For the reconstruction of a single layer, the source says the crosscoder makes more efficient use of dictionary features but less efficient use of training floating-point operations (Section 3.1).
- The source observes that most crosscoder features peak in one layer and decay in the layers around it, and that their decoder directions are much more stable across layers than chance would give, though they still drift substantially across layers (Section 3.2). That is an observation of the same experiment and is not stated here.
