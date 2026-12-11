---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's open-weight mixture-of-experts vision-language model of December 2026, with 35 billion parameters in its backbone and 56.8 billion in all, of which 3 billion act on each token, and a context of 1,048,576 tokens."
axis: architecture
source: "[[Qwen4-35B-A3B model card]]"
locator: "Model Overview"
# Release
developer: Qwen Team, Alibaba Group
released: "2026-12"
open-weights: true
license: Apache-2.0
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen4-35B-A3B/raw/main/config.json
# Size
parameters: 56823261843
active-parameters: 3e9
layers: 40
width: 2048
ffn-width: 512
head-dimension: 256
attention-heads: 16
key-value-heads: 2
vocabulary: 248320
context-length: 1048576
tied-embeddings: false
# Attention
layer-pattern: "10 × (3 Gated DeltaNet : 1 Qwen Sparse Attention)"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 1
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
multi-token-prediction: true
# Post-training
reasoning-mode: switchable
review: draft
---

**Qwen4-35B-A3B** is an open-weight mixture-of-experts language model with a vision encoder, released by the Qwen team at Alibaba in December 2026. Its 40 layers are laid out in ten blocks of four: three [[Gated DeltaNet]] layers and one Qwen Sparse Attention layer, whose indexer keeps a budget of 512 blocks, or 2048 tokens. Every layer is followed by a mixture-of-experts block with 256 experts of width 512, of which eight routed experts and one shared expert act on each token. The residual stream is widened to four branches of bottleneck rank 256, a design the card calls the Gated Residual, and a single n-gram embedding layer of 10,000,000 bigram and trigram entries sits at layer 2. The model has 35 billion parameters in its backbone, of which 3 billion act on each token, and 20 billion of n-gram embedding tables and 2 billion in a one-layer multi-token-prediction module in addition, 56,823,261,843 in all. Its native context is 1,048,576 tokens, and it answers in a thinking mode whose effort is set to one of three levels, `xhigh`, `high` or `low`, or turned off.

```quote
- Type: Causal Language Model with Vision Encoder
- Training Stage: Pre-training & Post-training
- Language Model
    - Number of Parameters: 35B with 3B activated, plus 20B n-gram embedding and 2B MTP
    [...]
    - Number of Layers: 40
    - Hidden Layout: 10 × (3 × (Gated DeltaNet → MoE) → 1 × (Qwen Sparse Attention → MoE))
    [...]
    - Mixture Of Experts
        - Number of Experts: 256
        - Number of Activated Experts: 8 Routed + 1 Shared
        - Expert Intermediate Dimension: 512
    - Gated Residual:
        - Number of Branches: 4
        - Bottleneck Rank: 256
    - LM Output: 248320 (Padded)
    - MTP: 1 layer, trained with multi-steps
- Context Length: 1,048,576 natively.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with the card on the depth of 40 layers, the width of 2048, the expert width of 512, the 256 experts, the 8 active experts, the head dimension of 256, the 16 query heads, the 2 key and value heads, the vocabulary of 248,320 tokens and the context length of 1,048,576 tokens, and it gives the untied input and output embeddings, which the card does not state. Its `layer_types` lists 40 entries, 30 `linear_attention` and 10 `full_attention`, in the pattern of three linear layers to one full-attention layer that the card's hidden layout gives.
- `head-dimension`, `attention-heads` and `key-value-heads` describe the ten Qwen Sparse Attention layers: 16 query heads and 2 key and value heads of dimension 256. The thirty Gated DeltaNet layers have 32 value heads and 16 query and key heads of dimension 128, which the properties of the family do not have a place for.
- The card counts the 35 billion parameters and the 3 billion that act on each token separately from 20 billion of n-gram embedding tables and 2 billion of multi-token-prediction module, so `parameters` is the 56,823,261,843 of the released weights in all, and `active-parameters` the 3 billion. The safetensors metadata of the repository counts 56,823,261,808 bfloat16 parameters and 35 int64 elements; the index of the released files lists 113,646,523,896 bytes, which is two bytes for each bfloat16 parameter and eight for each int64.
- The number of shared experts is one, as the card states; the configuration has no key for it, only `shared_expert_intermediate_size` of 512.
- The card does not name the activation or the normalization. The configuration gives `hidden_act` as `silu` and `rms_norm_eps`, so the entry names [[SiLU]] and [[RMSNorm]].
- The entry leaves `token-mixer` empty because Qwen Sparse Attention is neither written nor planned in the catalogue, and a list that named only [[Gated DeltaNet]] would misstate the layer pattern, which is in `layer-pattern`. It leaves `connection` empty because the Gated Residual is neither written nor planned. It leaves `routing` empty because the card names no routing algorithm, although the configuration has a router auxiliary-loss coefficient of 0.001.
- The card gives the rotary position embedding dimension of 64 in the sparse-attention layers, a quarter of the head dimension of 256; the configuration gives a partial rotary factor of 0.25, an interleaved multimodal rotary embedding with sections of 11, 11 and 10, and a rotary base of 10,000,000.
- The entry leaves `norm-placement` and `qk-norm` empty, and the pretraining properties `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision` and `data` empty, and the post-training properties `post-training` and `distilled-from` empty: the card does not state them for this model. It says only that a post-training stage exists, and that the model was built on the same architecture and training techniques as Qwen4-Max, whose report it does not give.
- The card's citation block lists *On the Design of Qwen3.8-Next Architecture: Evaluation, Efficiency, and Training Stability* ([[qiu2026design]]) among the works to cite. That report describes the Gated DeltaNet layers, the Qwen Sparse Attention that replaces the full-attention layers, the four-branch Gated Residual and the n-gram embedding layer, but its numbers are those of Qwen3.8-Flash-Next, 125 billion parameters with 6 billion activated and 51 billion of n-gram embedding tables, and it says nothing of Qwen4-35B-A3B.
- The card gives the licence as Apache-2.0 and the month of December 2026 in its citation block; the Hugging Face record dates the repository 2026-12-03, which the entry does not take as a release day. The card was updated on 2026-12-07, when the multi-token-prediction module was replaced, with the main weights unchanged.
