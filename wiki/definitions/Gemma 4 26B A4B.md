---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 26-billion-parameter mixture-of-experts language model of April 2026, with 3.8 billion active parameters, hybrid local and global attention and open weights."
axis: architecture
source: "[[gemmateam2026gemma]]"
locator: "Section 1, Table 1 and Section 2"
# Release
developer: Google DeepMind
released: "2026-04"
open-weights: true
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/google/gemma-4-26B-A4B/raw/main/config.json
# Size
parameters: 2.6e10
active-parameters: 3.8e9
layers: 30
width: 2816
ffn-width: 704
head-dimension: 256
attention-heads: 16
key-value-heads: 8
vocabulary: 262144
context-length: 262144
tied-embeddings: true
# Attention
token-mixer: ["[[Multi-head attention]]", "[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "5 sliding : 1 full"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[GELU]]"
experts: 128
active-experts: 8
shared-experts: 1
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
multi-token-prediction:
data: Web documents, code and images, with a cutoff date of January 2025
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Gemma 4 26B A4B** is a decoder-only Transformer language model of Google DeepMind with 26 billion parameters in all and 3.8 billion active on one token, released with open weights under the Apache 2.0 licence. Its 30 blocks mix two token mixers: five blocks of local attention over a sliding window of 1024 positions for every block of full global attention, with grouped-query attention of 16 query heads over 8 key and value heads in the local blocks and 2 key and value heads in the global ones, where the keys are re-used as the values. Position is encoded with rotary position embeddings on every block: proportional rotary embeddings, with $p=0.25$ and a rotary base of 1,000,000, on the global blocks, and ordinary rotary embeddings, with a base of 10,000, on the local ones. Every block has pre-norm and post-norm [[RMSNorm]] and [[GELU]] feed-forward blocks; the mixture-of-experts blocks hold 128 routed experts of width 704, of which 8 act on one token, and the model card counts one shared expert beside them. Its text and image input passes a 550-million-parameter vision encoder of 27 layers before the decoder, and it reads a 262,144-token vocabulary over a context of 262,144 tokens.

The model card of the released weights counts 25.2 billion parameters in all and 3.8 billion active; the technical report splits the 26 billion of Table 1 into 550 million vision-encoder, 740 million embedding, 24,500 million transformer with 2,800 million active, and 430-million-parameter multi-token-prediction drafter parameters; the configuration file gives the architecture dimensions written above, and summing the shapes of the released weights' tensors gives 25.8 billion parameters.

```quote
Gemma 4 models follow a decoder-only Transformer architecture (Vaswani et al., 2017). Our models have pre-norm and post-norm with RMSNorm (Zhang and Sennrich, 2019), and QKNorm (Henry et al., 2020).

Dense and MoE: The Gemma 4 family of models comprises dense architectures, with effective 2.3B (E2B), effective 4.5B (E4B), 12B and 31B parameters, as well as an MoE model with 3.8B activated parameters for 26B total parameters (26B-A4B). [...] We improve memory efficiency by re-using keys as values in the global attention layers (except in E2B and E4B), i.e. , $\text{values}=\text{keys}$. We encode position with $p$-RoPE with $p=0.25$ on global attention layers and with RoPE on local attention layers, effectively reducing the global KV cache by 37.5%. The RoPE frequencies are set to 1M and 10k on global and local attention layers, respectively.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which the report and the model card do not give exactly. They agree with the model card on the 30 layers, the 1024-token sliding window, the 262K-token context and vocabulary, and the 8 active experts of 128; the card counts 25.2 billion total and 3.8 billion active parameters and counts 1 shared expert beside the 128, while summing the shapes of the released weights' tensors gives 25.8 billion; the report's Table 1 splits the 26 billion into 550 million vision encoder, 740 million embedder, 24,500 million transformer (2,800 million active) and 430 million drafter parameters, and the configuration gives the architecture dimensions but no parameter counts.
- The report gives the activation of no model and names no routing algorithm: the [[GELU]] of the feed-forward blocks is the configuration's `hidden_activation` of `gelu_pytorch_tanh`, and the routing entry is left empty, since the report says only that the model is a mixture-of-experts model and the configuration gives the 8 of 128 experts that act on one token. The model card's MoE table counts 1 shared expert beside the 128, and the entry's `shared-experts` is that count of the card; the report says nothing of a shared expert. The configuration gives `intermediate_size` 2112 beside `moe_intermediate_size` 704 for the routed experts, and the entry's `ffn-width` is the 704 of one expert.
- The report gives no head dimension; the configuration gives `head_dim` of 256 for the local blocks and `global_head_dim` of 512 for the global ones, and the entry's `head-dimension` is the 256 of the local blocks. The 2 key and value heads of the global blocks are the `num_global_key_value_heads` of the configuration; the report describes the global layers as re-using keys as values (values=keys), which the released tensors carry out — the global layers hold no v_proj. The quarter of the head dimensions that the global blocks rotate is the configuration's `partial_rotary_factor` of 0.25; the report gives only $p=0.25$.
- The 12 billion-parameter model of the family is encoder-free (Section 2.3), and this model has a 550-million-parameter vision encoder of 27 layers, whose numbers the configuration gives and Table 10 of the report confirms; the context of 262,144 tokens is the `max_position_embeddings` of the configuration, which the model card describes as 256K tokens and the report's long-context benchmarks run at about 256k tokens (Table 9).
- The report does not disclose the pre-training optimizer, batch size, learning-rate schedule, number of tokens or training precision; it says only that the pre-training follows a recipe similar to Gemma 3's, on web documents, code and images with a cutoff of January 2025 — the audio of the training data it lists for E2B, E4B and 12B, models whose audio encoders it describes — and the entry leaves those properties empty. The report says that its pre-trained models are turned into instruction-tuned models with a post-training approach similar to Gemma 3's, with a thinking mode added; the entry names no post-training method, since the report names none, and sets `reasoning-mode` to switchable, as the thinking mode of the model is configurable.
- The report describes a separate multi-token-prediction drafter head used for speculative decoding (Section 2.6, Table 1), and Table 1 counts its 430 million parameters; the entry leaves `multi-token-prediction` empty, since the report says nothing of the main model's own training objective beyond next-token prediction.
