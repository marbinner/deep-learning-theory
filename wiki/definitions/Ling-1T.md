---
type: definition
kind: object
family: trained-model
summary: "Inclusion AI's open-weight mixture-of-experts language model of October 2025, with 1T parameters (51B active), 256 routed experts with 8 active and 1 shared per token, and a 32K context extended to 128K with YaRN."
axis: architecture
source: "[[ling2025every]]"
locator: "Section 2.1, Table 1; Sections 3.2, 4 and 5.1"
# Release
developer: Inclusion AI
released: "2025-10"
# The model card at https://huggingface.co/inclusionAI/Ling-1T gives the licence and the release, and about 50B activated parameters against the 51B of the report (Remarks).
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/inclusionAI/Ling-1T/raw/main/config.json
# Size
parameters: 1.0e12
active-parameters: 5.1e10
layers: 80
width: 8192
ffn-width: 2048
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 157184
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 4
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
# Pretraining
training-tokens: 2.0e13
optimizer: "[[AdamW]]"
batch-size: "18,144 (the report does not give its unit; ramped up over the first ≈500B tokens)"
precision: [fp8, bf16]
multi-token-prediction: true
data: "The Ling 2.0 pre-training corpus: web pages, books, papers and Wikipedia, a code corpus of 660 programming languages, a mathematics corpus, about 30 languages of multilingual text (4% of the data) and about 1.2T long-text tokens; the share of reasoning data rises from 32% to 46% over pre-training"
# Post-training
reasoning-mode: switchable
review: draft
---

**Ling-1T** is the largest of the three non-thinking (instruct) models of Ling 2.0, a mixture-of-experts language model of one trillion parameters, 51 billion of them active on each token, released with open weights under the MIT licence by Inclusion AI. Its 80 blocks each hold grouped-query attention with 64 query heads and 8 key and value heads, [[RoPE]] on only the first 64 dimensions of each head's 128, QKNorm, a feed-forward block of [[SwiGLU]] with 256 routed experts of width 2048, 8 of them active per token plus one shared expert, routed by an [[Auxiliary-loss-free load balancing]] bias on sigmoid router scores (the released configuration sets `score_function: sigmoid`; the report does not name the scoring function), and the first 4 blocks dense; each block uses [[RMSNorm]] with pre-normalization. It was pretrained on 20T tokens at a 4K context and mid-trained on 150B tokens at 32K, the context then extended to 128K with [[YaRN]], entirely in FP8, with [[AdamW]] under a warmup-stable-merge schedule that merges checkpoints in place of decaying the learning rate, and post-trained by decoupled fine-tuning, the Evo-CoT reinforcement learning with its sentence-level LPO optimizer, and a Group Arena Reward; the model card gives the released Ling-1T weights the download "32K -> 128K (YaRN)", where the report demonstrates the 128K context on Ling-mini-2.0.

```quote
Ling 2.0 models adopt a unified “high-sparsity, fine-grained” design: each model is configured with 256 routed experts, activates 8 experts plus 1 shared expert, yielding an overall activation ratio of approximately 3.5%. [...] Additionally, we designate the initial 1, 1, and 4 layers of the three models, respectively, as dense layers. [...] In the attention layers, Ling 2.0 models employ standard grouped-query attention (GQA) (Ainslie et al., 2023) with 8, 16, or 32 key-value heads to reduce KV cache size during decoding; it employs SwiGLU and RMSNorm with pre-normalization to improve representational efficiency and stability. [...] Furthermore, we implement Partial RoPE (Su et al., 2024), applying rotary position embeddings only to the first 64 dimensions of the attention heads, to bolster the model’s length extrapolation capabilities.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which agrees with Table 1 of the report on the depth (80), the hidden size (8192), the expert width (2048), the query heads (64), the 256 routed experts, the 8 active and 1 shared expert and the first 4 dense layers, and with Section 3.2.1 on the head dimension (128); the key-value heads (8) come from the configuration alone, the report giving only the range 8, 16 or 32 for the three models. It adds the exact vocabulary, the dense feed-forward width (18432, with `ffn-width` here the width of one expert, as in the other mixture-of-experts entries) and the untied input and output embeddings. Where the report and the configuration differ, the configuration describes the released weights, and both are named here.
- The vocabulary: the report says 156K tokens (Section 2.1), the configuration gives `vocab_size` 157184; the entry keeps the configuration's exact number.
- The context length: the configuration gives `max_position_embeddings` 32768 and no `rope_scaling`; the report extends the context to 128K with YaRN in mid-training and demonstrates the 128K context on Ling-mini-2.0 (Section 3.2.2, NIAH in Figure 6), and the model card gives Ling-1T's download as "32K -> 128K (YaRN)", with the `rope_scaling` field added at run time. The `context-length` property keeps the trained 32768 of the configuration.
- The activated parameters: the report gives 51B (line "Ling-1T: 1 trillion total parameters with 51B activated"; Table 1 prints 51.0); the model card of the released weights gives about 50B, and no exact count is published anywhere. The entry keeps the report's number.
- The learning-rate schedule is the warmup-stable-merge (WSM) scheduler of Tian et al. (2025b), which replaces decay with checkpoint merging (Section 3.2.3); the wiki has no entry for it in the family `schedule`, so `schedule` is left empty. The model card cites its paper as arXiv:2507.17634.
- The optimizer is AdamW with $\beta_1 = 0.9$, $\beta_2 = 0.95$, weight decay 0.1 and gradient-norm clipping 1.0 (Section 3.2.1). The batch size is 18,144 in Table 1, which gives no unit; it is ramped up over the first about 500B tokens (Section 3.2.1).
- The precision: the report trains entirely in FP8 with fine-grained block-wise quantization, against a BF16 baseline, and the configuration sets `torch_dtype` to bfloat16 and the router to fp32 (Section 5.1); the entry names both.
- Multi-token prediction is trained with depth 1 and loss weight 0.1 as an auxiliary objective (Sections 2.2 and 3.2.1); the wiki's `multi-token-prediction` property is a yes or no, so it says yes.
- The post-training is decoupled fine-tuning (DFT) with an instant-response and an in-depth-reasoning system prompt, the Evo-CoT paradigm, the sentence-level policy optimizer LPO and the Group Arena Reward with RubriX (Section 4). None of these has an entry of the family `rl-algorithm` or `loss` in the wiki, so `post-training` is left empty. The report calls the three released models non-thinking (instruct) models whose reasoning depth Evo-CoT scales with the problem (Sections 1 and 4.2), and DFT gives the model an instant-response and an in-depth-reasoning mode (Table 5), which `reasoning-mode` records as switchable.
- The token mixer is grouped-query attention, which the report names; it builds on [[Multi-head attention]], and the entry links the one the catalogue plans for it. The report does not state how the blocks are connected beyond the standard residual stream of a Transformer, so `connection` is left empty.