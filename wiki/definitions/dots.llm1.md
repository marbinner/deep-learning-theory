---
type: definition
kind: object
family: trained-model
summary: "Rednote's open-weight mixture-of-experts language model of June 2025, with 142B parameters of which 14B act on each token."
axis: architecture
source: "[[huo2025dots]]"
locator: "Section 2, Section 4.2, Appendix B Table 6"
# Release
developer: rednote (rednote-hilab)
released: "2025-06-06"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/rednote-hilab/dots.llm1.base/raw/main/config.json
# Size
parameters: 1.42e11
active-parameters: 1.4e10
layers: 62
width: 4096
ffn-width: 10944
head-dimension:
attention-heads: 32
key-value-heads: 32
vocabulary: 152064
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 6
shared-experts: 2
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 1
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens: 1.12e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "64 M tokens, raised to 96 M at 6 T tokens and to 128 M at 8.3 T tokens"
precision:
multi-token-prediction:
data: "A balanced 1:1 mixture of Chinese and English data, processed in three stages — document preparation, rule-based processing and model-based processing — with no synthetic data"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**dots.llm1** is a decoder-only mixture-of-experts language model released by rednote with open weights in June 2025. It has 142 billion parameters, of which 14 billion are activated for each token: 62 Transformer blocks of width 4096 whose feed-forward networks are mixture-of-experts layers in all but the first block, with 128 routed experts and 2 shared experts, the router sending each token to the top 6 routed experts in addition to the 2 shared ones, and each expert a two-layer [[SwiGLU]] network. Its token mixer is vanilla [[Multi-head attention]] with [[RMSNorm]] applied to the queries and keys before their product, its position encoding is [[RoPE]], and its experts are balanced by [[Auxiliary-loss-free load balancing]] together with a sequence-wise balance loss; the embeddings and the output layer are untied. The base model was pretrained on 11.2 trillion tokens with [[AdamW]] under a [[Warmup-stable-decay]] schedule, extended from an 8K to a 32K context on 128 billion tokens, and the instruction-tuned variant, dots.llm1.inst, was fine-tuned on about 400 thousand instruction instances and then by rejection sampling. The report says that no synthetic data was used during pretraining.

```quote
The dots.llm1 model is a decoder-only Transformer architecture (Vaswani et al., 2017), where each layer consists of an attention layer and a Feed-forward Network(FFN). Unlike dense models such as Llama (AI@Meta, 2024a) or Qwen (Yang et al., 2024), the FFN is replaced with a Mixture of Experts (MoE) module (Jiang et al., 2024; DeepSeek-AI, 2024a; DeepSeek-AI, 2024b; DeepSeek-AI et al., 2024). [...] Our implementation features 128 routed experts and 2 shared experts activated for all tokens, with each expert implemented as a fine-grained, two-layer FFN utilizing SwiGLU (Shazeer, 2020) activation.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released base weights, whose address is in `config`. The report's Appendix B gives the same hidden size 4096, feed-forward width 10944, 62 layers, 32 attention heads, 32 key-value heads, vocabulary 152064, 128 routed experts, 2 shared experts and top-6 routing. The report says the first layer has a vanilla dense feed-forward network and the others a mixture of experts, which the configuration states as `first_k_dense_replace: 1` and `moe_layer_freq: 1`; the configuration's `intermediate_size` of 10944 is the width of that dense block, and `ffn-width` gives it, while one expert has `moe_intermediate_size` 1408, whose value is recorded here.
- `head-dimension` is left empty: neither the report nor the configuration states it. The configuration gives 32 attention heads over a hidden size of 4096, but the entry does not divide to obtain a number that no source gives.
- `precision` is left empty. The report says only that the gating layer is computed in FP32 rather than BF16, which is a statement about one part of the model and not about the precision of training, and the configuration's `torch_dtype` of `bfloat16` is the precision of the released weights.
- `normalization` and `norm-placement` are left empty: the report states RMSNorm only for the query and key projections (Section 2), which the entry records in `qk-norm`, and neither the report nor the configuration says where the normalization layers of the residual stream stand or that they are RMSNorm. The configuration's `rms_norm_eps` is the epsilon of a RMSNorm layer and does not say which layer it belongs to.
- `connection` and `layer-pattern` are left empty: the report says nothing about the residual connections, and it describes the attention only as vanilla multi-head attention, with no alternation of token mixers to record.
- `post-training` is left empty: the report states supervised fine-tuning and rejection-sampling fine-tuning (Section 5.1), and the catalogue has no entry of the families `rl-algorithm` or `loss` for either. `reasoning-mode` is left empty because the report does not describe a separate long-reasoning mode, and `distilled-from` because the report says that the model is trained without reliance on model distillation, while it says that a small subset of open-source responses was refined using teacher models.
- The context length of 32768 is the configuration's `max_position_embeddings`; the report says that the context was extended from 8K to 32K (Section 4.3), and the model card gives 32K.
- The release date is the date the model card's news section gives, 2025.06.06. The licence is the model card's MIT.
