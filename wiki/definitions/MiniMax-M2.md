---
type: definition
kind: object
family: trained-model
summary: "MiniMax's open-weight mixture-of-experts language model of October 2025, with 229.9 billion parameters of which 9.8 billion act on each token and a context of 192K tokens, built for agentic use."
axis: architecture
source: "[[minimax2026m2]]"
locator: "Section 2.1"
# Release
developer: MiniMax
released: "2025-10"
open-weights: true
license: "MIT with an attribution clause for large commercial products"
modalities: text
config: https://huggingface.co/MiniMaxAI/MiniMax-M2/raw/main/config.json
# Size
parameters: 2.299e11
active-parameters: 9.8e9
layers: 62
width: 3072
ffn-width: 1536
head-dimension: 128
attention-heads: 48
key-value-heads: 8
vocabulary: 200064
context-length: 196608
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 0
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.92e13
multi-token-prediction: true
data: "Web documents, academic literature, books, programming code and structured question-answering content, with code, mathematics and STEM upsampled; 19.9T tokens in the constant phase and 9.3T in the decay phase that extended the context from 8K to 192K tokens"
# Post-training
reasoning-mode:
built-from: ["[[Auxiliary-loss-free load balancing]]"]
review: draft
---

**MiniMax-M2** is a mixture-of-experts language model of the MiniMax-M2 series, which MiniMax released with open weights under the MIT licence (its LICENSE adds an attribution clause) and built for agentic use: it contains 229.9 billion parameters in all, of which 9.8 billion act on each token. Its 62 decoder-only Transformer blocks each hold a full [[Multi-head attention|multi-head attention]] layer with 48 query heads and 8 key and value heads — [[Grouped-query attention]] — and a mixture-of-experts feed-forward layer of 256 fine-grained experts of width 1536, of which 8 act on each token, routed by sigmoid gating with learnable per-expert bias terms of the kind of [[Auxiliary-loss-free load balancing]] and no shared expert; the queries and keys are [[RMSNorm|normalized]] before their product, positions are encoded by [[RoPE]] on its last 64 dimensions, and each block adds its output to the residual stream by a [[Residual connection]]. The model was pretrained on 29.2 trillion tokens — 19.9 trillion in a constant phase and 9.3 trillion in a decay phase that extended the context window from 8K through 32K to 192K tokens — with a [[Multi-token prediction]] module of one module during pre-training, expanded to three by weight copying for speculative decoding, and post-trained by supervised fine-tuning for interleaved thinking and then reinforcement learning with CISPO, the clipped importance-sampling policy optimization of MiniMax-M1. The report presents it as an interleaved-thinking model, which alternates explicit deliberation and tool execution within a single trajectory.

```quote
M2 is a large-scale sparse language model based on a Mixture-of-Experts (MoE) architecture, designed to scale model capacity while maintaining a low per-token compute budget. It contains 229.9B total parameters, with 9.8B activated per token. The model is implemented as a 62-layer decoder-only Transformer with a hidden dimension of 3,072 and a vocabulary size of 200,064, and is pre-trained on 29.2T tokens with a maximum context length of 192K. [...] Each Transformer block in M2 consists of a multi-head self-attention module followed by a Mixture-of-Experts (MoE) feed-forward layer. For attention, M2 adopts full multi-head attention across all layers, using 48 query heads and 8 key-value heads (GQA) (Ainslie et al., 2023). Rotary Position Embeddings (RoPE) (Su et al., 2024) are applied throughout the model. [...] The MoE feed-forward layer contains 256 fine-grained experts (Dai et al., 2024), with 8 experts activated per token. Routing is implemented using sigmoid gating with learnable expert-specific bias terms, which improves load balancing while greatly reducing reliance on auxiliary losses (Wang et al., 2024a) (Section 2.2.1).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Section 2.1 of the report on the depth of 62, the width of 3072, the vocabulary of 200,064, the 48 query heads, the 8 key-value heads, the 256 experts, the 8 active experts and the context of 196,608 tokens (192K), and it gives the expert width of 1536, the head dimension of 128, the untied input and output embeddings, the rotary dimension of 64 of the 128-wide head, the rotary base of 5,000,000, the SiLU activation of the experts and the absence of shared experts (`shared_intermediate_size: 0`), none of which the report states.
- The report gives 229.9 billion parameters and 9.8 billion activated; the model card of the released weights rounds these to 230 billion and 10 billion, and the safetensors index of the release counts 228.7 billion parameters in total — 227.4 billion in FP8, 1.2 billion in BF16 and 48.8 million in FP32. The entry follows the report.
- The report does not state the optimizer of pre-training, its schedule, the batch size or the precision of pre-training, so those properties are left empty. The released weights are quantized to FP8 block-wise (128 × 128 blocks, dynamic activation scaling) by the configuration's `quantization_config`; this is the format of the released weights, not a stated precision of training, and `precision` is left empty.
- The routing is sigmoid gating with learnable per-expert bias terms and a small auxiliary load-balancing loss (coefficient 0.001 in the configuration), which the report presents as reducing reliance on auxiliary losses while citing the auxiliary-loss-free balancing of Wang et al. The entry links `routing` to [[Sparsely-gated mixture of experts]], the conventional top-$k$ routing the report takes as its starting point, and names [[Auxiliary-loss-free load balancing]] under `built-from` for the bias term; the report does not say that the bias follows that rule's update, which moves the bias by a fixed step after every batch.
- The report states that queries and keys are normalized before their product only through the configuration (`use_qk_norm: true`); the report itself does not mention QK-norm, pre-normalization or residual connections, which the modelling file of the release confirms: [[RMSNorm]] before each sublayer and a residual connection around each.
- The configuration lists all 62 layers as full attention (`attn_type_list` all 1), as the report states; the model has no dense feed-forward layer and no sliding-window attention.
- The report says nothing about the licence, the release or open weights. The model card [MiniMaxAI/MiniMax-M2](https://huggingface.co/MiniMaxAI/MiniMax-M2) says that MiniMax releases and open-sources the model and gives the licence as "modified MIT" and the repository's creation date as 2025-10-22; the LICENSE file is the MIT licence with one added clause requiring products with more than 100 million monthly active users or more than 30 million US dollars in annual recurring revenue to display "MiniMax M2" on their user interface. `open-weights` and `license` are therefore recorded from the model card and its LICENSE file, which are not paper notes; the report is dated 2026-05-26 on arXiv, later than the release of the weights.
- No source says that the reasoning can be turned off: the report does not mention a reasoning mode, the model card describes the model only as an interleaved thinking model whose thinking the user should keep, and the report evaluates its later checkpoints with thinking enabled, so `reasoning-mode` is left empty.
- CISPO, the reinforcement-learning algorithm of post-training, is not an entry of the catalogue, written or planned, so `post-training` is left empty; the report names it as adapted from MiniMax-M1 (Section 6.1.4).