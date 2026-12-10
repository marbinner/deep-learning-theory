---
type: result
summary: In a Gemma Scope dictionary, the main latent for "starts with S" does not fire on the token _short, where a token-aligned "short" latent fires and carries the first-letter direction instead.
rigor: empirical
provenance: published
source: "[[chanin2024absorption]]"
locator: "Section 5.2"
shows: ["[[Feature absorption]]"]
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Gemma-2-2B residual stream (definition)]]"]
unreported: [algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

In the Gemma Scope dictionary of width 16k at layer 3 of Gemma-2-2B, with an average of 59 active latents, the latent the paper identifies as the main "starts with S" latent, 6510, is highly aligned with a linear probe for "starts with S" and classifies the first letter with an F1 of 0.81. It does not fire on the token `_short`, although the probe classifies that token correctly and the model can spell it. The token-aligned latent 1085 fires on variants of "short" instead, has a cosine similarity of 0.12 with the probe, and activates with about five times the magnitude of latent 6510 on that token, so that it contributes a similar amount of the probe direction.

The paper reports that ablating latent 1085 on `_short` lowers the first-letter metric more than ablating any other latent, and that the effect disappears when the probe direction is projected out of the latent before the ablation. It concludes that the "starts with S" feature is absorbed into the "short" latent.

```quote
The Gemma Scope layer 3, 16k width, 59 L0 SAE has a latent, 6510, which appears to act as a classifier for "starts with S", achieving an F1 of 0.81. However, this latent fails to activate on some tokens the probe can classify, and which the model can spell, such as the token _short.
```

## Method

The first-letter metric is the logit of the correct first letter minus the mean logit of the other 25 letters, evaluated on the final token of an in-context prompt of the first-letter task. The ablation sets one latent of the dictionary to zero, with the reconstruction error added back to the model's activations, and the metric is recomputed; the ablation effect is the baseline metric minus the ablated one, computed with integrated gradients. The paper reports that after projecting the probe direction out of latent 1085, ablating it no longer has a significant effect on the metric.

## Remarks

The statement is a case study of one latent on one token. The paper presents it as an example of a general failure, and its measurement of the rate over many dictionaries is [[Feature absorption rate rises with dictionary width and sparsity]].

The paper does not report how the Gemma Scope autoencoders were trained, so the algorithm and the initialization of the autoencoder are left unreported here.
