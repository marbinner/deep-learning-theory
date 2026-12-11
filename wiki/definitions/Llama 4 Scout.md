---
type: definition
kind: object
family: trained-model
summary: "Meta's open-weight multimodal mixture-of-experts language model of April 2025, with 109 billion parameters of which 17 billion act on each token, 16 experts and a context of 10 million tokens."
axis: architecture
source: "[[abdullah2025evolution]]"
locator: "Sections 2.1, 2.2 and 5"
# Release
developer: Meta
released: "2025-04-05"
open-weights: true
license: "Llama 4 Community License"
modalities: [text, image]
config: https://huggingface.co/meta-llama/Llama-4-Scout-17B-16E/raw/main/config.json
# Size
parameters: 108641793536
active-parameters: 1.7e10
layers: 48
width: 5120
ffn-width: 8192
head-dimension: 128
attention-heads: 40
key-value-heads: 8
vocabulary: 202048
context-length: 10485760
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: "3 chunked local attention (RoPE) : 1 full attention (NoPE), the iRoPE pattern"
positional-encoding: ["[[RoPE]]", "[[NoPE]]"]
qk-norm: true
# Feed-forward
activation: "[[SiLU]]"
experts: 16
active-experts: 1
shared-experts: 1
routing: "[[Switch routing]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 4e13
optimizer:
schedule:
batch-size:
precision: fp8
multi-token-prediction:
data: "About 40 trillion tokens of multimodal data, text, image and video, from publicly available and licensed sources and from Meta's products and services, including public posts on Instagram and Facebook and interactions with Meta AI, in 200 languages, with a knowledge cutoff of August 2024."
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Llama 4 Scout** is Meta's open-weight, natively multimodal mixture-of-experts language model of April 2025, released with 108,641,793,536 parameters of which 17 billion act on each token. It has 48 blocks of width 5120, every one a mixture-of-experts block with 16 routed experts of intermediate width 8192, one shared expert and one routed expert acting on each token; its attention has 40 query heads and 8 key-value heads of dimension 128, and its tokenizer has 202,048 tokens. The attention follows the iRoPE design: three layers carry [[RoPE]] and attend within chunks of 8192 tokens, and the fourth carries no positional encoding ([[NoPE]]) and attends over the whole sequence, repeated over the 48 layers, and queries and keys are normalized before their product on the layers with RoPE. The model fuses text and image tokens early, through a vision encoder based on MetaCLIP that was trained separately alongside a frozen Llama model, and it is pretrained on more than 30 trillion tokens of text, image and video in 200 languages (the survey; the model card gives about 40 trillion tokens for Scout), with FP8 precision (the announcement), then post-trained by lightweight supervised fine-tuning, online reinforcement learning and lightweight [[Direct preference optimization|DPO]] (the announcement). Its context extends to 10,485,760 tokens, it was released on 5 April 2025 under the Llama 4 Community License (the model card), and its weights are published in BF16.

```quote
In April 2025, Meta unveiled LLaMA 4 Scout and Maverick. Both have 17B active parameters organized in a sparse Mixture-of-Experts (MoE) framework, meaning they each route tokens through subsets of many “experts" sub-networks. LLaMA 4 Scout has 16 experts, while LLaMA 4 Maverick has 128 experts. [...] Critically, these models support a 10-million-token context window orders of magnitude beyond prior LLMs.
```

## Remarks

- The entry's `source` is the survey [[abdullah2025evolution]], which describes Llama 4 Scout and is on arXiv. The official announcement (https://ai.meta.com/blog/llama-4-multimodal-intelligence/) and the model card (https://huggingface.co/meta-llama/Llama-4-Scout-17B-16E) are the primary descriptions; they are kept as the paper notes `meta2025llama4` and `meta2025llamascout` and cited by their URLs, and the survey cites the announcement. The survey is a secondary source and does not give the architecture numbers, which are from the configuration file.
- The numbers of the architecture are those of the configuration file of the released weights. It gives 48 layers, a hidden size of 5120, an expert intermediate width of 8192, 40 query heads and 8 key-value heads of dimension 128, 16 routed experts with one acting on each token, a vocabulary of 202,048 tokens, a longest position of 10,485,760 tokens and untied input and output embeddings. The model card rounds the total to 109 billion parameters and the active parameters to 17 billion.
- The exact total of 108,641,793,536 parameters is the sum in the safetensors index of the repository, read from the Hugging Face API for `meta-llama/Llama-4-Scout-17B-16E`; the model card gives 109B. The active parameter count is the model card's and the blog's 17B, which neither source gives to the last digit.
- The blog describes the shared expert in the paragraph about Llama 4 Maverick and gives Llama 4 Scout's 16 experts without saying how many are shared. The configuration has no key for shared experts; the reference implementation of Llama 4 (`meta-llama/llama-models`, `models/llama4/moe.py`) gives every mixture-of-experts layer one shared expert, and the entry follows it. The same implementation has the pre-normalization and the residual connections that the entry records, and applies the query-key normalization of the configuration only on the layers that carry RoPE.
- The configuration sets `moe_layers` to all 48 layer indices and `interleave_moe_layer_step` to 1, so the model has no dense feed-forward layer; this differs from Llama 4 Maverick, whose layers alternate dense and mixture-of-experts blocks. The blog's sentence about alternating layers describes Maverick.
- The router sends each token to the single routed expert with the highest score, which is the top-1 token choice that the catalogue records as [[Switch routing]]; in the reference implementation the score passes through a sigmoid, and the configuration sets `router_aux_loss_coef` to 0.001 for load balancing. The shared expert is recorded separately in `shared-experts`.
- The configuration sets `no_rope_layers` to the repeating pattern 1, 1, 1, 0, so every fourth layer is a NoPE layer, and the layers with RoPE use chunked attention with a chunk of 8192 tokens while the NoPE layers use full attention. The blog calls the resulting interleaving iRoPE and says that Llama 4 Scout is pretrained and post-trained with a 256K context, with the 10M context reached by long-context extension in mid-training.
- The blog states that Llama 4 training uses FP8 precision and gives Llama 4 Behemoth's FP8 pre-training as its example; the model card says the released Scout weights are BF16. The entry gives the training precision as FP8.
- The blog says that Llama 4 Scout and Llama 4 Maverick are distilled from Llama 4 Behemoth, its 288-billion-active-parameter model with 16 experts and nearly two trillion parameters in all, which was still training. Llama 4 Behemoth is neither written nor planned as an entry of the catalogue, so `distilled-from` is left empty.
- The blog does not name the optimizer, the learning-rate schedule or the batch size of pre-training, and the model card does not state them either; those properties are left empty. Neither source says whether the model predicts more than the next token, and neither states its reasoning mode. The post-training property links only [[Direct preference optimization]], the one method of the three that is written or planned as an entry of the catalogue; supervised fine-tuning and the online reinforcement-learning stage have none.
- The configuration file of the released base weights is gated on Hugging Face. The numbers above were read from the configuration of the released instruction-tuned checkpoint, which has the same text architecture, as published in the public `unsloth/Llama-4-Scout-17B-16E-Instruct` repository.
