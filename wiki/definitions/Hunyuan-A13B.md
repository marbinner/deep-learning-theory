---
type: definition
kind: object
family: trained-model
summary: "Tencent's open-weight 80-billion-parameter Mixture-of-Experts language model with 13 billion active parameters per token and a switchable fast-thinking and slow-thinking mode."
axis: architecture
source: "[[tencent2026hunyuan]]"
locator: "Abstract; Sections 2.1, 2.2 and 2.3; Table 1"
# Release
developer: Tencent
released: "2025-06"
open-weights: yes
license: "Tencent Hunyuan Community License Agreement"
modalities: text
config: https://huggingface.co/tencent/Hunyuan-A13B-Instruct/raw/main/config.json
# Size
parameters: 80393183232
active-parameters: 1.3e10
layers: 32
width: 4096
ffn-width: 3072
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 128167
context-length: 32768
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[SwiGLU]]"
experts: 64
active-experts: 8
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 2.0e13
optimizer:
schedule: "[[Linear warmup]]"
batch-size:
precision:
multi-token-prediction:
data: "A 20T-token corpus curated by the Hunyuan-TurboS pipeline, with 250 billion tokens of high-quality STEM data."
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Hunyuan-A13B** is Tencent's open-weight language model, a sparse Mixture-of-Experts decoder trained on a 20T-token corpus: it has 80 billion parameters in all and activates 13 billion per input, with one shared expert always on and 8 of 64 fine-grained routed experts active per token, under [[Grouped-query attention]], rotary position embeddings and [[SwiGLU]] feed-forward blocks. Its post-training pairs supervised fine-tuning with [[Group relative policy optimization]] and trains a dual-mode chain-of-thought, so a `/no_think` tag gives a fast-thinking answer and a `/think` tag a slow-thinking one, with slow thinking the default.

```quote
The Hunyuan-A13B model employs a fine-grained MoE architecture (Dai et al., 2024). Specifically, it consists of 1 shared expert and 64 fine-grained non-shared experts, all operating with identical intermediate dimension. [...] During the training stage, the shared expert remains perpetually active, while only 8 non-shared experts are activated simultaneously. The model features 13 billion active parameters within a total parameter count of 80 billion.

For the activation function, we adopt SWiGLU (Shazeer, 2020), maintaining consistency with both Hunyuan-Large (Sun et al., 2024) and Hunyuan-TurboS (Liu et al., 2025). Hunyuan-A13B incorporates Grouped-Query Attention(GQA, Ainslie et al., 2023) in its attention layers to enhance KV Cache memory efficiency. The tokenizer of Hunyuan-A13B is the same as Hunyuan-Large (Sun et al., 2024), with a vocabulary size of 128K.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, `tencent/Hunyuan-A13B-Instruct`, which agrees with Table 1 of the report on the depth, the width, the feed-forward width, the query and key-value heads, the number of experts and the activated experts. Where the two differ the configuration is followed: the report writes the vocabulary as 128K and the configuration gives 128167, and the report's long-context stage extends the window to 256K while the released weights carry `max_position_embeddings` of 32768. The report gives no head dimension; the configuration gives 128.
- The report says the model has 80 billion total and 13 billion active parameters; the safetensors metadata of the released weights counts 80393183232, which the entry gives as `parameters`, and 13 billion, which it gives as `active-parameters`.
- The model was released to the open-source community in June 2025, on 2025-06-27 by the license of the weights and 2025-06-25 by the date the repository was created; the report says that it is released to the community but gives no date. The weights carry the Tencent Hunyuan Community License Agreement, which the report does not name; it does not apply in the European Union, the United Kingdom and South Korea.
- The long-context stage adopts NTK-aware positional encoding, with alpha 50 at 32K and alpha 1000 at 256K, identical to Hunyuan-TurboS; the released configuration keeps `rope_theta` of 10000 with dynamic scaling of alpha 1000. The report never says the attention uses rotary embeddings: the configuration's `use_rotary_pos_emb` and `norm_type` of `rms` are what `positional-encoding` and `normalization` rest on, the word "rope" appearing in the report only in the title of the Peng–Quesnelle reference it cites.
- The configuration skips no layer for dense feed-forward blocks (`moe_layer_num_skipped` is 0), so every layer is a Mixture-of-Experts layer and `dense-layers` is 0. Its `dense_list` reads `[4096, 0]`, which the report does not explain.
- The report gives no pre-training optimizer, batch size or training precision, and says nothing about where the normalization sits in a block or about the residual connections, so those properties are left empty. The schedule is the warmup of the foundation stage followed by a cosine decay, which the entry names by its first phase.
- The report names no model the weights are distilled from, and the entry gives no `distilled-from`.