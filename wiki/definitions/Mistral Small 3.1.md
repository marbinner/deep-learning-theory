---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's open-weight 24-billion-parameter language model of March 2025, which adds image understanding and a 128k-token context to Mistral Small 3."
aliases: ["Mistral Small 3.1 Instruct", "Mistral-Small-3.1-24B-Instruct-2503"]
axis: architecture
source: "[[Mistral Small 3.1 model card]]"
locator: "Model card"
# Release
developer: Mistral AI
released: "2025-03-17"
open-weights: true
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/mistralai/Mistral-Small-3.1-24B-Instruct-2503/raw/main/config.json
# Size
parameters: 2.4e10
layers: 40
width: 5120
ffn-width: 32768
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 131072
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
review: draft
---

**Mistral Small 3.1** is Mistral AI's open-weight large language model of March 2025, released in a base checkpoint and an instruction-tuned one, which adds image understanding and a context of up to 128k tokens to the text model it builds on. Its text stack has 40 layers of width 5120, each with [[Grouped-query attention]], 32 query heads and 8 key and value heads of dimension 128, rotary position embeddings and [[RMSNorm]], and a feed-forward block of width 32768 with the [[SiLU]] activation. A vision encoder of 24 layers, of width 1024 and with 14-pixel patches, takes images of up to 1540 pixels and passes them to the text model through a patch-merge projector.

```quote
Building upon Mistral Small 3 (2501), Mistral Small 3.1 (2503) adds state-of-the-art vision understanding and enhances long context capabilities up to 128k tokens without compromising text performance. With 24 billion parameters, this model achieves top-tier capabilities in both text and vision tasks. This model is an instruction-finetuned version of: Mistral-Small-3.1-24B-Base-2503.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. The model card gives the size, 24 billion parameters, and the context, which the configuration's longest sequence of 131,072 tokens gives exactly and the card states as 128k, since 131,072 = 128 × 1,024. The card gives no number of layers, width, heads or feed-forward width, and no technical report is published with the model, so the configuration and the card are the sources of this entry.
- The 32 query heads and 8 key and value heads of dimension 128 make the attention grouped-query attention, in which four query heads share each key and value head. The configuration names the positional encoding by its `rope_theta` of 1,000,000,000 and the normalization by `rms_norm_eps`, and sets `hidden_act` to `silu`.
- The configuration has no mixture-of-experts fields and gives one feed-forward width, 32768, for the layers, so nothing in the sources states a mixture of experts; `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty rather than repeat `parameters`.
- The vision encoder is the configuration's `vision_config`: 24 layers of width 1024, with patches of 14 pixels and images of up to 1540 pixels, whose features enter the text model through a patch-merge projector.
- The announcement and the card do not state where the normalization layers stand, whether the blocks use residual connections, whether queries and keys are normalized, whether the input and output embeddings are tied, or what the pretraining data, the number of tokens, the optimizer, the schedule, the batch size and the precision were; those properties are left empty. The card says only that the instruction-tuned checkpoint is fine-tuned from the base checkpoint.
- The release date is that of the [[Mistral Small 3.1 announcement]] announcement, 17 March 2025, which the repository name gives as 2503. The Apache 2.0 licence is stated by the announcement for Mistral Small 3.1 and by the card for the Instruct checkpoint.
