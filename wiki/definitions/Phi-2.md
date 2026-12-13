---
type: definition
kind: object
family: trained-model
summary: "Microsoft's 2.7-billion-parameter open-weight decoder-only Transformer of December 2023, trained on 1.4T tokens of synthetic and filtered web data and not aligned with RLHF or instruction tuning."
axis: architecture
source: "[[abdin2024phi]]"
locator: "Section 1; the configuration of the released weights and the `transformers` implementation of the architecture; the announcement (`javaheripi2023phi`) and model card (`microsoft2023phi`)"
# Release
developer: Microsoft
released: "2023-12-12"
open-weights: yes
license: MIT
modalities: [text]
config: https://huggingface.co/microsoft/phi-2/raw/main/config.json
# Size
parameters: 2.7e9
active-parameters:
layers: 32
width: 2560
ffn-width: 10240
head-dimension: 80
attention-heads: 32
key-value-heads: 32
vocabulary: 51200
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: no
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Parallel attention and feed-forward]]"
# Pretraining
training-tokens: 1.4e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A 250B-token mixture of NLP synthetic data created by AOAI GPT-3.5 and filtered web data from Falcon RefinedWeb and SlimPajama assessed by AOAI GPT-4, with synthetic datasets for common sense reasoning and general knowledge and web data filtered for educational value and content quality (model card, Training; announcement, Key Insights Behind Phi-2)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Phi-2** is Microsoft's 2.7-billion-parameter open-weight decoder-only Transformer language model. The Phi-3 technical report calls it the previous model trained on the same data recipe of filtered web and synthetic data, with 2.7 billion parameters; the announcement says it was trained with a next-word prediction objective on 1.4T tokens from multiple passes over a mixture of synthetic and web data for natural language and coding, for 14 days on 96 A100 GPUs, and released without reinforcement learning from human feedback or instruction tuning. Its 32 blocks have a width of 2560 and a feed-forward width of 10240, with 32 query heads and 32 key and value heads of dimension 80, a vocabulary of 51,200 tokens and a context of 2048 tokens; the `transformers` implementation applies [[GELU]] in the feed-forward blocks and [[RoPE|rotary position embeddings]] to the first 40% of each head's coordinates, puts [[Layer normalization (definition)|layer normalization]] before the attention and feed-forward sublayers, applies those two sublayers to the same normalized input and sums their outputs with the residual, and leaves the input and output embeddings untied. The announcement ([Microsoft Research Blog](https://www.microsoft.com/en-us/research/blog/phi-2-the-surprising-power-of-small-language-models/)) also says the model starts from the 1.3-billion-parameter [[Phi-1.5]] and embeds its knowledge in Phi-2, a scaled knowledge transfer, and the model card ([Hugging Face](https://huggingface.co/microsoft/phi-2)) gives the 250B-token data mixture of synthetic data from AOAI GPT-3.5 and filtered web data from Falcon RefinedWeb and SlimPajama assessed by AOAI GPT-4.

```quote
For example our previous model trained on this data recipe, phi-2 (2.7B parameters), matched the performance of models $25$ times larger trained on regular data.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights at the address in `config`: 32 layers, a hidden size of 2560, an intermediate size of 10240, 32 attention heads, 32 key and value heads, a vocabulary of 51200 tokens, a maximum position of 2048 tokens, untied input and output embeddings, `hidden_act: gelu_new`, `partial_rotary_factor: 0.4`, `rope_theta: 10000` and `qk_layernorm: false`. The announcement and the model card give none of these except the 2.7 billion parameters, the 2048-token context and the next-word prediction objective; the configuration describes the released weights.
- The head dimension is not a key of the configuration; it follows as the width of 2560 divided by the 32 attention heads, 80.
- The `transformers` implementation of the Phi architecture applies `nn.LayerNorm` before the attention and feed-forward sublayers of each block and a final `nn.LayerNorm` after the last block; it applies attention and the feed-forward network to the same normalized input and adds their outputs with the residual, the arrangement the catalogue entry [[Parallel attention and feed-forward]] describes. Neither the announcement nor the configuration states the normalization or its placement, so those values are the implementation's.
- The announcement says Phi-2 starts from the 1.3-billion-parameter [[Phi-1.5]] and embeds its knowledge in Phi-2, a scaled knowledge transfer. It says the model starts from Phi-1.5, not that it was trained on Phi-1.5's outputs, so `distilled-from` is left empty and the transfer is named here.
- The announcement and the model card say the model is a base model with no reinforcement learning from human feedback and no instruction tuning, so `post-training` is left empty. They give no optimizer, learning-rate schedule, batch size, training precision or multi-token prediction, so those properties are left empty.
- The model card ([Hugging Face](https://huggingface.co/microsoft/phi-2)) gives the 250B-token data mixture, the 1.4T training tokens, the 96 A100-80G GPUs and the 14 days; the announcement gives the same training-token count and hardware and says the web data were filtered for educational value and content quality. The release date is the announcement's publication date, 12 December 2023; the model card gives the MIT licence.
- Phi-2 has no technical report of its own. The source is the Phi-3 technical report, which describes it as the previous model trained on the same data recipe; the announcement and the model card give the release, the training details and the licence.
- The configuration's `torch_dtype` is float16, the format of the released weights, not a training precision, so `precision` is left empty.
- `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty: neither the announcement, the model card nor the configuration names a mixture of experts or a count of dense layers.
