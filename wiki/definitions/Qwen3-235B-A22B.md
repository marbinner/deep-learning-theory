---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 235-billion-parameter open-weight mixture-of-experts language model of April 2025, with 22 billion active parameters and switchable thinking and non-thinking modes."
axis: architecture
source: "[[yang2025qwen3]]"
locator: "Section 2; Table 2"
# Release
developer: Alibaba's Qwen team
released: "2025-04"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-235B-A22B/raw/main/config.json
# Size
parameters: 235093634560
active-parameters: 2.2e10
layers: 94
width: 4096
ffn-width: 1536
head-dimension: 128
attention-heads: 64
key-value-heads: 4
vocabulary: 151669
context-length: 40960
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 8
shared-experts: 0
routing:
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection:
# Pretraining
training-tokens: 3.6e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: Text in 119 languages and dialects from coding, STEM, reasoning, books and multilingual sources, with text extracted from PDF documents by Qwen2.5-VL and synthetic data from Qwen2.5, Qwen2.5-Math and Qwen2.5-Coder
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Qwen3-235B-A22B** is the flagship open-weight mixture-of-experts language model of Alibaba's Qwen3 series, with 94 layers of width 4096 and 235,093,634,560 parameters in all, of which 22 billion act on one token. Each block has grouped-query attention with 64 query heads of dimension 128 and 4 key and value heads, [[RoPE]], [[RMSNorm]] with pre-normalization, and QK-norm on the queries and keys; its feed-forward block is a fine-grained mixture of 128 experts of width 1536, of which 8 act on a token, with no shared expert and a global-batch load-balancing loss. The tokenizer has 151,669 tokens, while the released configuration pads its embedding to 151,936, and the configuration sets the longest position to 40,960. The model was pretrained on 36 trillion tokens of 119 languages and dialects in three stages: over 30 trillion tokens at a sequence length of 4,096, about 5 trillion more of higher-quality data with a larger proportion of STEM, coding, reasoning and synthetic data, and hundreds of billions at 32,768 with the RoPE base frequency raised from 10,000 to 1,000,000. It was then post-trained in four stages, a long chain-of-thought cold start, reinforcement learning with [[Group relative policy optimization]], a fine-tuning that fuses thinking and non-thinking modes, and general reinforcement learning, so that it answers either after a long chain of thought or directly.

```quote
The Qwen3 series includes 6 dense models, namely Qwen3-0.6B, Qwen3-1.7B, Qwen3-4B, Qwen3-8B, Qwen3-14B, and Qwen3-32B, and 2 MoE models, Qwen3-30B-A3B and Qwen3-235B-A22B. The flagship model, Qwen3-235B-A22B, has a total of 235B parameters with 22B activated ones. [...] The architecture of the Qwen3 dense models is similar to Qwen2.5 (Yang et al., 2024b), including using Grouped Query Attention (GQA, Ainslie et al., 2023), SwiGLU (Dauphin et al., 2017), Rotary Positional Embeddings (RoPE, Su et al., 2024), and RMSNorm (Jiang et al., 2023) with pre-normalization. Besides, we remove QKV-bias used in Qwen2 (Yang et al., 2024a) and introduce QK-Norm (Dehghani et al., 2023) to the attention mechanism to ensure stable training for Qwen3. [...] The Qwen3 MoE models share the same fundamental architecture as the Qwen3 dense models. [...] We follow Qwen2.5-MoE (Yang et al., 2024b) and implement fine-grained expert segmentation (Dai et al., 2024). The Qwen3 MoE models have 128 total experts with 8 activated experts per token. Unlike Qwen2.5-MoE, the Qwen3-MoE design excludes shared experts. Furthermore, we adopt the global-batch load balancing loss (Qiu et al., 2025) to encourage expert specialization.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 2 of the report on the 94 layers, the 64 query heads and 4 key and value heads, the 128 experts with 8 active, and it gives what Table 2 does not: a hidden size of 4096, a head dimension of 128, a `vocab_size` of 151,936 that pads the embedding, untied input and output embeddings, and a longest position of 40,960.
- `parameters` is the exact number of weights in the safetensors record of the released checkpoint, 235,093,634,560, all in bfloat16. The report and the model card give 235B in all and 22B active, and the card gives 234B outside the embeddings; the entry rounds the active parameters to $2.2 \times 10^{10}$.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 1536. The configuration's `intermediate_size` is 12288, the width of a dense feed-forward block, but `mlp_only_layers` is empty and `decoder_sparse_step` is 1, so all 94 blocks are mixture-of-experts blocks and `dense-layers` is 0.
- The report gives the tokenizer's vocabulary as 151,669 tokens, which the released tokenizer files confirm: `vocab.json` has 151,643 entries and `tokenizer_config.json` adds 26 tokens. The configuration's `vocab_size` is 151,936, the padded size of the embedding, not the tokenizer's vocabulary, so `vocabulary` is 151,669.
- The context length is the configuration's `max_position_embeddings` of 40,960, with `rope_scaling` null and a `rope_theta` of 1,000,000. The model card explains that this default reserves 32,768 tokens for outputs and 8,192 for typical prompts, and gives the context as 32,768 tokens natively and 131,072 with YaRN; the report's Table 2 gives 128K, and Section 3.2 describes a long-context stage at a sequence length of 32,768 with the RoPE base frequency raised to 1,000,000 and YaRN and Dual Chunk Attention giving a four-fold increase at inference. The entry records the longest sequence that the released configuration declares without scaling.
- The report does not describe the residual connections, so `connection` is empty.
- The routing sends each token to 8 of the 128 experts, with `router_aux_loss_coef` 0.001 and no shared expert, as the report and the configuration say. The wiki has no entry for it: the page it plans, [[Sparsely-gated mixture of experts]], is not written and its router is noisy, which the report does not describe, and [[DeepSeekMoE]] is defined by shared experts, which the Qwen3 mixture of experts excludes, so `routing` is empty.
- The report gives no optimizer, no name for the learning-rate schedule, no number for the batch size and no training precision; it says that a learning rate and a batch size were set by scaling laws, and that the learning-rate decay is accelerated in the reasoning stage. Those properties are therefore empty.
- The report describes no multi-token-prediction layer and the configuration has none, so `multi-token-prediction` is empty rather than false: no source says that the model is trained to predict more than the next token.
- The report's post-training has four stages: long chain-of-thought cold-start supervised fine-tuning, reasoning reinforcement learning with GRPO on 3,995 query-verifier pairs, a supervised fine-tuning stage that fuses the thinking and non-thinking modes, and general reinforcement learning. The families that `post-training` takes have no entry for supervised fine-tuning, so only [[Group relative policy optimization]] is named. `reasoning-mode` is `switchable` because the `/think` and `/no_think` flags select the mode.
- `distilled-from` is empty: the model is one of the two teacher models, with Qwen3-32B, in the strong-to-weak distillation of the smaller Qwen3 models, not a student.
- `released` is the month in which the repository of the released weights was created, 2025-04-27, as [the model card](https://huggingface.co/Qwen/Qwen3-235B-A22B) shows; the report is dated 2025-05-14. The Apache 2.0 licence is stated in the report's abstract and in the model card.
- The positional encoding is [[RoPE]] alone: the released configuration has `rope_scaling` null, and YaRN is named for inference on long sequences, not in the configuration.
