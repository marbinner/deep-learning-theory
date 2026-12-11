---
type: definition
kind: object
family: trained-model
summary: "Liquid AI's 8.3-billion-parameter mixture-of-experts language model of October 2025, with 1.5 billion active parameters and a hybrid backbone of gated short convolutions and grouped-query attention, released with open weights."
axis: architecture
source: "[[amini2025lfm2]]"
locator: "Section 2.3, Table 1"
# Release
developer: Liquid AI
released: "2025-10-07"
open-weights: true
license: LFM Open License v1.0
modalities: text
config: https://huggingface.co/LiquidAI/LFM2-8B-A1B/raw/main/config.json
# Size
parameters: 8.3e9
active-parameters: 1.5e9
layers: 24
width: 2048
ffn-width: 1792
head-dimension: 64
attention-heads: 32
key-value-heads: 8
vocabulary: 65536
context-length: 128000
# Attention
layer-pattern: "18 gated short convolutions : 6 full-attention blocks, the attention at layers 3, 7, 11, 15, 19 and 22"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 32
active-experts: 4
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 2
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
# Pretraining
training-tokens: 1.3e13
precision: [bf16, fp8]
multi-token-prediction: false
data: 60% English, 25% multilingual and 15% code, with half the code examples using a fill-in-the-middle objective
# Post-training
post-training: "[[Direct preference optimization]]"
review: draft
---

**LFM2-8B-A1B** is a mixture-of-experts language model of Liquid AI, built for on-device inference, with 8.3 billion parameters in all and 1.5 billion that act on one token. Its 24 blocks keep the LFM2 hybrid backbone: 18 blocks mix tokens with a gated short convolution of kernel size 3, and 6 use [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 64, under [[RoPE]] and QK-norm. The first two blocks have a dense [[SwiGLU]] feed-forward layer of width 7168, and each of the other 22 has a mixture of 32 SwiGLU experts of width 1792, of which the top 4 act on a token, chosen by a normalized sigmoid router with adaptive routing biases for load balancing, the rule of [[Auxiliary-loss-free load balancing]]. All blocks use pre-norm [[RMSNorm]], and the vocabulary has 65,536 tokens. The model was pretrained for 12T tokens and then mid-trained for 1T at a context of 32,768 tokens, with next-token prediction and a decoupled Top-K distillation from LFM1-7B as the teacher, and post-trained by supervised fine-tuning, a family of length-normalized direct alignment objectives of which [[Direct preference optimization|length-normalized DPO]] is a special case, and model merging.

```quote
LFM2-8B-A1B (8.3B total, 1.5B active) targets the on-device regime where compute per token, not weight storage, dominates perceived latency. By activating only a sparse subset of experts per token, the model attains 3–4B-class quality (Table 7) at roughly 1.5B-class decode cost. We keep the fast LFM2 hybrid backbone (Section 2.2) and replace dense MLPs with sparse MoE MLPs in most layers. For stability, the first two layers remain dense while all subsequent layers include an MoE block. Experts themselves are SwiGLU MLPs. Each MoE layer has 32 experts and selects the Top-k${=}4$ experts per token with a normalized sigmoid router and adaptive routing biases for load balancing (Liu et al., 2024). See Table 1 for a summary of the main LFM2-8B-A1B settings.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth, the width, the width of the dense feed-forward layer, the 32 query heads and 8 key and value heads of dimension 64, the 32 experts with 4 active and the expert width of 1792. The configuration gives the vocabulary of 65,536 tokens, which the report also states in Section 2.2. It has no head dimension; the width of 2048 over 32 query heads gives 64.
- The context length is the longest position of the configuration, 128,000. The report and the model card both give a context of 32,768 tokens, which is the length at which the model was trained; the entry follows the configuration for the released weights and records the trained length here.
- The feed-forward width is that of one routed expert, 1792. The two dense blocks have an intermediate width of 7168, which the configuration gives as `intermediate_size` and Table 1 as the backbone's FF dim.
- The report describes the backbone as gated short convolution blocks interleaved with grouped-query attention. The catalogue has no entry for the gated short convolution, which mixes tokens in 18 of the 24 blocks, so `token-mixer` is left empty rather than name only the 6 attention blocks; the body links the attention and the `layer-pattern` gives the count of both.
- The report states pre-norm RMSNorm around each sublayer but does not name a residual connection, so `connection` is left empty.
- The report says that each mixture-of-experts layer has 32 experts and that 4 act on a token. It names no shared expert, and the configuration has no field for one, so `shared-experts` is left empty.
- The pretraining mixture is that of the report, 60% English, 25% multilingual and 15% code, for the released checkpoint.
- The report gives 12T tokens for the initial pretraining phase and 1T for the long-context mid-training that follows it, so the entry counts 13T in all. The model card gives a training budget of 12T tokens.
- The report states neither the optimizer nor the batch size of pretraining, and gives the learning-rate schedule of the mid-training phase only as an accelerated decay. The AdamW settings, the cosine decay and the batch of Section 4.2.2 are those of supervised fine-tuning, and the entry leaves those properties of pretraining empty.
- The model card gives the training precision as mixed BF16/FP8; the report states bfloat16 for the supervised fine-tuning stage and does not state the precision of pretraining.
- The report does not state whether the input embedding and the output layer share their weights, so `tied-embeddings` is left empty.
- Post-training is supervised fine-tuning, then a family of length-normalized direct alignment objectives, of which length-normalized DPO is a special case, then model merging. The model card calls the second stage a custom DPO with length normalization, and the entry links [[Direct preference optimization]].
- The pretraining distils the outputs of LFM1-7B, which the catalogue has no entry for, so `distilled-from` is left empty.
- The report is of 2025-11-28; the model card dates the released repository 2025-10-07, which the entry gives as the release date.
