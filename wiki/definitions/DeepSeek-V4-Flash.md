---
type: definition
kind: object
family: trained-model
summary: "DeepSeek-AI's open-weight mixture-of-experts language model of April 2026, with 284 billion parameters of which 13 billion act on each token and a context of one million tokens."
axis: architecture
source: "[[deepseek2026towards]]"
locator: "Section 4.2.1"
# Release
developer: DeepSeek-AI
released: "2026-04"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash/raw/main/config.json
# Size
parameters: 2.84e11
active-parameters: 1.3e10
layers: 43
width: 4096
ffn-width: 2048
head-dimension: 512
attention-heads: 64
key-value-heads: 1
vocabulary: 129280
context-length: 1048576
tied-embeddings: false
# Attention
layer-pattern: "2 sliding-window, then CSA and HCA interleaved"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 6
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Manifold-constrained hyper-connections]]"
# Pretraining
training-tokens: 3.2e13
optimizer: "[[Muon]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "75.5M tokens"
precision: [fp8, fp4]
multi-token-prediction: true
data: "Mathematical text, code, web pages and long documents, more than 32T tokens, built on the DeepSeek-V3 corpus with a larger multilingual corpus, long-document curation and agentic data added during mid-training"
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
built-from: ["[[Hash routing]]", "[[Auxiliary-loss-free load balancing]]"]
review: draft
---

**DeepSeek-V4-Flash** is a mixture-of-experts language model of the DeepSeek-V4 series, released with open weights, with 284 billion parameters in all and 13 billion activated for each token. Its 43 Transformer blocks carry a hybrid attention that interleaves Compressed Sparse Attention, which compresses the key-value cache of every four tokens into one entry and attends to the top 512 compressed entries selected by a lightning indexer, with Heavily Compressed Attention, which compresses every 128 tokens into one entry and keeps dense attention; the first two layers use sliding-window attention alone, and the later layers add a branch over the 128 most recent tokens. The feed-forward layers are [[DeepSeekMoE]] layers with one shared expert and 256 routed experts of width 2048, six of which act on each token, and the first three use [[Hash routing]]; the load is balanced without an auxiliary loss, with a small sequence-wise balance loss. The residual stream is carried by four [[Manifold-constrained hyper-connections|hyper-connection]] streams whose mixing matrix is projected onto the doubly stochastic matrices by 20 Sinkhorn-Knopp iterations, and queries and key-value entries are normalized with [[RMSNorm]] before the core attention. The model is pretrained on 32 trillion tokens with [[Muon]] for most parameters and [[AdamW]] for the embedding, the prediction head, the mHC biases and gating factors and the normalization weights, under a linear warm-up of 2000 steps, a constant learning rate and a cosine decay, and post-trained by supervised fine-tuning, [[Group relative policy optimization|GRPO]] and multi-teacher on-policy distillation; it supports three reasoning modes, non-think, high and max.

```quote
We set the number of Transformer layers to 43 and the hidden dimension $d$ to 4096. For the first two layers, we use pure sliding window attention. For the subsequent layers, CSA and HCA are used in an interleaved manner. [...] We employ MoE layers in all Transformer blocks, but use the Hash routing strategy for the first 3 MoE layers. Each MoE layer consists of 1 shared expert and 256 routed experts, where the intermediate hidden dimension of each expert is 2048. Among the routed experts, 6 experts will be activated for each token. The multi-token prediction depth is set to 1. As for mHC, the expansion factor $n_{\text{hc}}$ is set to 4, and the number of Sinkhorn-Knopp iterations $t_{\text{max}}$ is set to 20. Under this configuration, DeepSeek-V4-Flash comprises 284B total parameters, of which 13B are activated for each token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with the report on the depth of 43, the width of 4096, the expert width of 2048, the 64 query heads, the head dimension of 512, the single key-value head, the 256 routed experts, the 6 active experts and the context length of 1,048,576 tokens. It gives the vocabulary of 129,280 tokens, which the report rounds to 128K, and the untied input and output embeddings, which the report does not state.
- The configuration lists 44 compression ratios: 0 for the first two layers, then 4 and 128 alternating for 40 entries, then 4, then 0. The report's 43 layers therefore have 21 CSA layers and 20 HCA layers if the last entry belongs to the one multi-token-prediction layer; the report does not state the counts.
- The report does not state where the normalization stands relative to each block, so the entry leaves `norm-placement` empty; it says that all unspecified details follow DeepSeek-V3.
- The model has no dense feed-forward layer: all 43 blocks are mixture-of-experts blocks, and the first three use hash routing instead of the learned router. The entry leaves `token-mixer` empty because Compressed Sparse Attention and Heavily Compressed Attention are neither written nor planned in the catalogue; the model uses both, with a sliding-window branch.
- The report does not state the precision of pre-training in one place: it says that the FP4 quantization-aware training of the post-training stage reuses the existing FP8 training framework, and that the routed expert parameters use FP4. The model card gives the released weights as FP4 + FP8 mixed, and the entry gives `precision` as FP8 and FP4.
- The report gives 284 billion parameters; the model card of the released weights counts 291 billion in its safetensors index, seven billion more, and neither source says what the difference is. The entry follows the report for `parameters` and `active-parameters`.
- The model card [deepseek-ai/DeepSeek-V4-Flash](https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash) gives the MIT licence and the released weights as FP4 + FP8 mixed, with the MoE expert parameters in FP4 and most other parameters in FP8; the Hugging Face record gives the repository's creation date of 2026-04-22, and the report is dated 2026-04-26. Neither states a release day. The configuration file, whose address is in `config`, gives the exact vocabulary of 129,280 tokens, the untied input and output embeddings, and the YaRN scaling of the rotary position encoding, none of which the report states.
