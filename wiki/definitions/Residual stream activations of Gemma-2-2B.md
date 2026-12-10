---
type: definition
kind: object
axis: data
summary: The residual stream activations at layer 12 of Gemma-2-2B on text from the Pile, used to train and evaluate sparse autoencoders.
source: "[[karvonen2025saebench]]"
locator: "Section 4 and Appendix B"
review: draft
---

**Residual stream activations of Gemma-2-2B** are the vectors read from the residual stream at layer 12 of Gemma-2-2B, on text from the Pile with a context length of 1,024 tokens. They are the inputs to the sparse autoencoders that SAEBench trains and evaluates in its main comparisons.

```quote
We train multiple variants sweeping over widths (4k, 16k, and 65k latents) and sparsities ($L_{0}$ ranging from 20 to 1000) on residual stream activations obtained at middle layers of Gemma-2-2B (layer 12; Gemma Team et al. (2024)). [...] Dataset The Pile Batch size 2,048 LLM context length 1,024
```

## Remarks

The source normalizes the activations to have unit mean squared norm during training and folds the normalization constant into the weights afterwards, so the autoencoders do not require normalized activations at evaluation. The paper also trains a suite of autoencoders on Pythia-160M at layer 8, but it reports that the supervised metrics behave substantially differently there and focuses on Gemma-2-2B for its main comparisons. This condition is the Gemma-2-2B suite alone.
