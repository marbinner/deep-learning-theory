---
type: definition
kind: object
family: trained-model
summary: "OpenBMB's dense causal language model of February 2024 with 2.4 billion non-embedding parameters, trained in three stages — stable, decay and supervised fine-tuning — with the warmup-stable-decay schedule."
aliases: [MiniCPM-2.4B]
axis: architecture
source: "[[hu2024minicpm]]"
locator: "Table 2; Sections 6.1-6.3 and 7.1-7.3; Appendix A.1 and Appendix C"
# Release
developer: "ModelBest and Tsinghua NLP (OpenBMB)"
released: "2024-02"
open-weights: yes
license: "General Model License (GML)"
modalities: [text]
config: https://huggingface.co/openbmb/MiniCPM-2B-sft-bf16/raw/main/config.json
# Size
parameters: 2.724880896e9
active-parameters:
layers: 40
width: 2304
ffn-width: 5760
head-dimension: 64
attention-heads: 36
key-value-heads: 36
vocabulary: 122753
context-length: 4096
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: no
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.1e12
optimizer: "[[Adam]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "3.93 M tokens"
precision:
multi-token-prediction:
data: "Around 1T tokens for the stable stage, mostly from open corpora: CommonCrawl for Chinese, Dolma, C4 and the Pile for English, and code from the Stack and StarCoder; the decay stage mixes in [[UltraChat]], SlimOrca, OssInstruct and EvolInstruct together with proprietary SFT data (Section 6.3)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**MiniCPM-2B** is the dense causal language model that ModelBest and Tsinghua NLP's OpenBMB released in February 2024, the model the report calls MiniCPM-2.4B, with 2.4 billion non-embedding parameters. Its 40 blocks of width 2304 each hold [[Multi-head attention]] with 36 query heads and 36 key and value heads of dimension 64 (the paper applies [[Grouped-query attention]] only to the 1.2B model), a feed-forward block of width 5760 with the [[SwiGLU]] activation, [[RMSNorm]], and a [[Residual connection]] whose output is scaled by the depth scaling of the Tensor Program, with [[RoPE]] positions and a tied input and output embedding. The report counts 2,442,057,984 non-embedding parameters and says that the embedding adds 0.3B; the configuration's dimensions give 2,724,880,896 in all. The vocabulary holds 122,753 tokens, and Section 7.2 extends the context length of MiniCPM-2.4B from 4,096 to 128,000 tokens. It is trained in three stages: a stable stage on about 1T tokens with the [[Warmup-stable-decay]] schedule and [[Adam]], at a maximum learning rate of 0.01 and a batch of 3.93M tokens; a decay stage that mixes high-quality SFT data into the pretraining data under exponential annealing, the source's `T` set to 5000 steps (20B tokens); and a supervised fine-tuning stage of about 6 billion tokens. The report adopts a deeper and thinner architecture than [[Phi-2]]'s, 40 layers against 32, shares the input and output embedding to make the model smaller, and uses a relatively large vocabulary of 122,753 tokens because MiniCPM targets both English and Chinese. The report introduces the MiniCPM family, which it builds as MiniCPM-DPO, MiniCPM-128K and MiniCPM-MoE.

```quote
Vocabulary. We use two tokenizers of 122,753 vocabulary size for MiniCPM-2.4B and 73,440 vocabulary for MiniCPM-1.2B. A small vocabulary for 1.2B favors efficiency without harming much performance. Details of the tokenizers are in Appendix C. Including the embedding parameters increases total parameters by 0.3B and 0.2B respectively.

Shared Input-output Layer.
For SLM, the embedding takes up a large parameter space. To make the model parameters smaller, we use the Embedding Sharing techniques for both MiniCPM-2.4B and MiniCPM-1.2B.

Deep-and-thin Network. We train MiniCPM-2.4B before training MiniCPM-1.2B. When training MiniCPM-2.4B, we adopt a deeper and thinner architecture compared to Phi-2 (Javaheripi & Bubeck, 2023) (40 layers compared to 32 layers). Recently, Liu et al. (2024) propose to train deep and thin networks for SLMs, which aligns with our perspective. Therefore, we further make the architecture deeper and thinner for MiniCPM-1.2B.

Group Query Attention. We train MiniCPM-2.4B without modification on the attention layer. Whereas we apply Group Query Attention (Ainslie et al., 2023) to MiniCPM-1.2B, inspired by Liu et al. (2024), to further reduce the parameters number.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `openbmb/MiniCPM-2B-sft-bf16`: 40 layers, a width of 2304, a feed-forward width of 5760, 36 query heads and 36 key and value heads, a vocabulary of 122,753 tokens, a maximum context of 4,096 tokens, `hidden_act` set to `silu` and `architectures` set to `MiniCPMForCausalLM`. It agrees with Table 2 of the report on the depth, the width, the feed-forward width, the head dimension of 64, the 36 query and key/value heads, the batch size and the training tokens; the vocabulary is Section 6.1's and the context Section 7.2's, and the configuration's `num_key_value_heads` equal to its `num_attention_heads` confirms the paper's statement that the 2.4B model uses unmodified multi-head attention. The report gives the architecture's numbers in Table 2, the vocabulary and the depth also in Section 6.1 and the context in Section 7.2; it does not name the activation or the normalization layer, and names positional encoding only in the 128K extension. The configuration describes the released weights.
- The total parameter count is the sum of the configuration's dimensions: the tied input and output embedding is $122{,}753 \times 2304 = 282{,}822{,}912$ parameters, and the 40 blocks together with the final normalization hold $2{,}442{,}057{,}984$, the report's non-embedding count in Table 2. The report states the second number exactly and rounds the embedding's share to 0.3B; adding the two gives 2,724,880,896, a number the report does not state.
- The entry records the feed-forward activation as [[SwiGLU]] because the released implementation's `MiniCPMMLP` computes `down_proj(act(gate_proj(x)) * up_proj(x))` with the configuration's `hidden_act` set to `silu`, which makes the block the gated unit of [[SwiGLU]]. The report does not name the activation.
- The report does not state where the normalization stands relative to each block, and the configuration does not say, so `norm-placement` is left empty; the released implementation applies `input_layernorm` before the attention and `post_attention_layernorm` before the feed-forward block.
- `qk-norm` is `no`: Appendix A.1 says that QK-Norm and independent weight decay were tried and that "we do not introduce QK-norm and independent weight decay in later experiments of MiniCPM". The same appendix fixes `scale_depth` 1.4, `scale_emb` 12 and an initialization standard deviation of 0.1 for the Tensor Program scaling.
- The report names [[RoPE]] in describing the 128K extension of this model, which applies NTK-Aware RoPE scaling (Section 7.2), and the released implementation's rotary embedding confirms it for the 4,096-token model.
- Table 2 gives 1.1T training tokens and Section 6.2 says "around 1T data" for the stable stage; the entry gives the table's 1.1T. The batch size is the section's 3.93 million, which the table rounds to 4M. The report states neither the number format of training nor whether the model predicts more than one token, so `precision` and `multi-token-prediction` are left empty; the configuration's `torch_dtype` of bfloat16 is the format of the released weights.
- The supervised fine-tuning stage is part of the training of the base model in Section 6.2, but no entry of the families `rl-algorithm` or `loss` names supervised fine-tuning, so `post-training` is left empty. The DPO model that Section 7.1 builds on this one is the separate released variant MiniCPM-2B-DPO, and [[Direct preference optimization]] has an entry; the entry is not that variant.
- The release date is the month of the technical blog, which the paper dates to 1 February 2024; the Hugging Face repository was created on 29 January 2024. The model card gives the licence of the weights as the General Model License (GML), with the repository's code under Apache-2.0, and gives English and Chinese text as its languages. The model card and the report both count 2.4B parameters excluding the embedding.
- The report's Section 6.3 names the data of the stable stage and of the decay stage; the entry's `data` follows it. The paper does not disclose the size of each corpus, so no finer breakdown is given.
