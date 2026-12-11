---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 30.7-billion-parameter dense decoder-only multimodal model of April 2026, with hybrid sliding-window and full attention, a 262,144-token context and open weights."
axis: architecture
source: "[[gemmateam2026gemma]]"
locator: "Section 2; Table 1; Section 2.4; the model card for the data"
# Release
developer: Google DeepMind
released: "2026-04"
open-weights: yes
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/google/gemma-4-31B/raw/main/config.json
# Size
parameters: 3.07e10
active-parameters:
layers: 60
width: 5376
ffn-width: 21504
head-dimension: 256
attention-heads: 32
key-value-heads: 16
vocabulary: 262144
context-length: 262144
tied-embeddings: yes
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "5 sliding : 1 full"
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: [pre, post]
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: yes
data: "Web documents, code, mathematics and images in over 140 languages, with a cutoff date of January 2025."
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Gemma 4 31B** is Google DeepMind's 30.7-billion-parameter dense decoder-only Transformer language model with a 550-million-parameter vision encoder, released with open weights under the Apache 2.0 licence as the largest dense member of the Gemma 4 family. Its 60 blocks interleave five [[Sliding-window attention|sliding-window attention]] layers of window 1024 with one full-attention layer, and every layer uses [[Grouped-query attention|grouped-query attention]] with 32 query heads, 16 key and value heads in the local layers and 4 in the global layers, where the keys also serve as the values; positions enter through [[RoPE|rotary position embeddings]], proportional on the global layers with a partial rotary factor of 0.25 and ordinary on the local ones. Each block holds a gated feed-forward network of width 21504 with a [[GeGLU]] nonlinearity, under [[RMSNorm]] before and after both sub-blocks, QK-norm on the queries and keys, and a [[Residual connection]]; the input and output embeddings are tied over a vocabulary of 262,144 tokens, and the model is made for a context of 262,144 tokens. It takes text and images as input, was trained with a four-layer multi-token-prediction drafter head for speculative decoding, and was post-trained with a thinking mode that can be switched on or off.

```quote
Gemma 4 models follow a decoder-only Transformer architecture (Vaswani et al., 2017). Our models have pre-norm and post-norm with RMSNorm (Zhang and Sennrich, 2019), and QKNorm (Henry et al., 2020). [...] Dense and MoE: The Gemma 4 family of models comprises dense architectures, with effective 2.3B (E2B), effective 4.5B (E4B), 12B and 31B parameters, as well as an MoE model with 3.8B activated parameters for 26B total parameters (26B-A4B). [...] Long-context efficiency: Our local to global attention ratio patterns follow Gemma Team (2025a), that is, 4-to-1 local attention blocks for E2B and 5-to-1 for the rest. We improve memory efficiency by re-using keys as values in the global attention layers (except in E2B and E4B), i.e. , $\text{values}=\text{keys}$. We encode position with $p$-RoPE with $p=0.25$ on global attention layers and with RoPE on local attention layers, effectively reducing the global KV cache by 37.5%.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights. It gives 60 layers, a width of 5376, a feed-forward width of 21504, 32 query heads, 16 key and value heads, a vocabulary of 262,144 tokens, a maximum position of 262,144, tied input and output embeddings, a sliding window of 1024, and five sliding layers followed by one full layer in each group of six. The model card agrees on the depth and the window, and the report on the 5-to-1 ratio and the 262k vocabulary.
- The configuration has two head widths and two numbers of key and value heads: 256 and 16 in the sliding layers, and 512 and 4 in the global layers. The entry gives the sliding-layer values, which 50 of the 60 layers use.
- The 30.7 billion parameters are those of the language model: Table 1 of the report counts 1,410 million in the embedder and 29,290 million in the rest, and the model card gives the same total. The released checkpoint also stores the 550-million-parameter vision encoder, so the safetensors metadata of the released weights counts 31,273,088,876 parameters, and the 500-million-parameter MTP drafter is a separate head (Table 1).
- The model is dense: it has no routed experts, and every parameter acts on every token. The entry therefore leaves `active-parameters` and the mixture-of-experts properties empty rather than repeat the 30.7 billion of `parameters`.
- The configuration names `gelu_pytorch_tanh` as the hidden activation, and the released weights have `gate_proj`, `up_proj` and `down_proj` in every feed-forward block, so the block is a gated linear unit with a GELU gate.
- The report gives the positional encoding as `p`-RoPE with `p = 0.25` on the global layers and RoPE on the local layers. The catalogue has an entry for RoPE and none for proportional RoPE, which is a variant of it.
- The `data` property follows the [model card](https://huggingface.co/google/gemma-4-31B), which lists web documents, code, mathematics and images in over 140 languages with a cutoff date of January 2025; Section 2.4 of the report lists web documents, code and images and gives the same cutoff.
- The report does not give the number of pre-training tokens, the optimizer, the learning-rate schedule, the batch size or the training precision, so those properties are empty. It describes post-training as similar to that of Gemma 3, with a thinking mode as a significant difference, and gives the data filtering and the PT/IT formatting but names no training method.
- The multi-token prediction is a separate four-layer drafter head trained with the model for speculative decoding, not a change to the next-token objective of the main model (Section 2.6).
