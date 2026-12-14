---
type: definition
kind: object
family: trained-model
summary: "Qwen's open-weight 30.5-billion-parameter mixture-of-experts language model of April 2025: 48 layers, 128 experts of which 8 act on each token, and switchable thinking and non-thinking modes."
axis: architecture
source: "[[yang2025qwen3]]"
locator: "Section 2; Table 2"
# Release
developer: "Alibaba's Qwen team"
released: "2025-04"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-30B-A3B/raw/main/config.json
# Size
parameters: 3.05e10
active-parameters: 3.3e9
layers: 48
width: 2048
ffn-width: 768
head-dimension: 128
attention-heads: 32
key-value-heads: 4
vocabulary: 151936
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 8
shared-experts: 0
routing: "[[DeepSeekMoE]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3.6e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A corpus of 36 trillion tokens in 119 languages and dialects: coding, STEM, reasoning tasks, books, multilingual texts and synthetic data, with text recognized from PDF-like documents by Qwen2.5-VL and refined by Qwen2.5, and tokens synthesized by the Qwen2.5, Qwen2.5-Math and Qwen2.5-Coder models"
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Qwen3-30B-A3B** is Qwen's open-weight mixture-of-experts language model, the smaller of the two MoE models of the Qwen3 family, with 30.5 billion parameters in all and 3.3 billion that act on one token. Its 48 blocks of width 2048 use [[Grouped-query attention]] with 32 query heads and 4 key and value heads of dimension 128, [[RoPE]] for positions with its base frequency raised to 1,000,000 and [[YaRN]] at inference for a four-fold increase in sequence length, which the model card validates up to 131,072 tokens, QK-norm on the queries and keys, [[RMSNorm]] with pre-normalization and [[Residual connection|residual connections]]. Every block's feed-forward network is a mixture of 128 routed experts of intermediate width 768 each, of which 8 act on a token, and the model keeps no shared experts; the report follows Qwen2.5-MoE and implements fine-grained expert segmentation and the global-batch load balancing loss, and the feed-forward blocks use the [[SwiGLU]] activation. It was pretrained in three stages on the Qwen3 corpus of 36 trillion tokens in 119 languages and dialects, the corpus of the whole family rather than a count for this model alone, and post-trained by strong-to-weak distillation from larger Qwen3 models, which imparts mode-switching: it answers in a thinking mode or a non-thinking mode, switched by the `/think` and `/no_think` markers.

```quote
The architecture of the Qwen3 dense models is similar to Qwen2.5 (Yang et al., 2024b), including using Grouped Query Attention (GQA, Ainslie et al., 2023), SwiGLU (Dauphin et al., 2017), Rotary Positional Embeddings (RoPE, Su et al., 2024), and RMSNorm (Jiang et al., 2023) with pre-normalization. Besides, we remove QKV-bias used in Qwen2 (Yang et al., 2024a) and introduce QK-Norm (Dehghani et al., 2023) to the attention mechanism to ensure stable training for Qwen3. [...] The Qwen3 MoE models share the same fundamental architecture as the Qwen3 dense models. [...] We follow Qwen2.5-MoE (Yang et al., 2024b) and implement fine-grained expert segmentation (Dai et al., 2024). The Qwen3 MoE models have 128 total experts with 8 activated experts per token. Unlike Qwen2.5-MoE, the Qwen3-MoE design excludes shared experts. Furthermore, we adopt the global-batch load balancing loss (Qiu et al., 2025) to encourage expert specialization.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 2 of the report on the 48 layers, the 32 query heads and 4 key and value heads and the 128 experts of which 8 act on a token, and it gives what Table 2 does not: the width of 2048, the expert width of 768, the head dimension of 128, the untied input and output embeddings, the RoPE base frequency of 1,000,000 and the vocabulary.
- Where the sources differ, this entry follows the configuration, which describes the released weights. The configuration sets the vocabulary to 151,936 tokens, while the report says the tokenizer has a vocabulary of 151,669. The configuration sets the longest position to 40,960, which the model card says reserves 32,768 tokens for outputs and 8,192 for typical prompts; the report's Table 2 gives a context length of 128K and the model card 32,768 natively and 131,072 tokens with YaRN, so the entry gives the native 32,768. The base model's configuration sets the longest position to 32,768.
- The model card gives 30.5B parameters in total and 3.3B activated, and 29.9B non-embedding; the safetensors record counts 30,532,122,624 parameters in bfloat16, which the card's 30.5B rounds. The report's Table 5 rounds the two numbers to 30B and 3B. The configuration does not count them.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 768. The configuration's `intermediate_size` of 6144 is the width of a dense feed-forward block, but its `mlp_only_layers` is empty and its `decoder_sparse_step` is 1, so all 48 blocks are mixtures of experts and `dense-layers` is 0.
- The report names the routing as fine-grained expert segmentation following Qwen2.5-MoE (Dai et al., 2024), whose entry is [[DeepSeekMoE]]; unlike the model of that entry, Qwen3-30B-A3B keeps no shared experts, and it balances the load with the global-batch load balancing loss (Qiu et al., 2025), for which the catalogue has no entry.
- The report does not name the optimizer, the schedule, the batch size or the training precision: it says the optimal learning rate and batch size are set for each model by scaling-law predictions (Section 3.2), so those properties are left empty; the released weights are in bfloat16. It does not state multi-token prediction either.
- `training-tokens` is the corpus of the whole Qwen3 family, not a count for this model alone: the report says all Qwen3 models are trained on 36 trillion tokens in three stages, over 30 trillion at a sequence length of 4,096, about 5 trillion more with a higher share of STEM, coding, reasoning and synthetic data, and hundreds of billions at a sequence length of 32,768 with the RoPE base frequency raised from 10,000 to 1,000,000 and YaRN and Dual Chunk Attention for a four-fold increase in sequence length at inference.
- The report post-trains the lightweight models, Qwen3-30B-A3B among them, by strong-to-weak distillation in two phases, off-policy on the outputs of teacher models in both thinking modes and then on-policy with the student's logits aligned with a teacher's to minimise the KL divergence, instead of the flagship models' four-stage pipeline (Section 4.5). It does not say whether the teacher is Qwen3-32B or Qwen3-235B-A22B, so `distilled-from` is empty, and the catalogue has no entry for distillation in the families that `post-training` takes, so that property is empty too.
- `reasoning-mode` is switchable: the report describes the two modes of the Qwen3 models in one model, switched by the `/think` and `/no_think` flags of the chat templates and controlled by a token budget for the thinking process, with thinking the default mode; the model card documents the switch for this model through `enable_thinking` and the same two markers.
- The report does not use the word "residual" and does not describe the connections between the blocks; `connection` names the residual connection of the transformer block whose modifications the report lists, taken from the released implementation, in which the `Qwen3Moe` layer of Hugging Face `transformers` (the `architectures` field of the configuration) adds the output of each sub-block to its input.
- `released` is the month of the release. The dates come from the sources outside the paper, which this note names: the Hugging Face API record of the repository of the post-trained model (created 2025-04-27, its weight shards committed on 2025-04-28), the Qwen blog (2025-04-29) and the arXiv record of the report (submitted 2025-05-14). The paper itself carries no release date.
- The report is signed "Qwen Team" and names no company; the weights are published by the Qwen organization on Hugging Face, and the hub that plans this page describes the model as Alibaba's Qwen team's.