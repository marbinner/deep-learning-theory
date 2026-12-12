---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 480-billion-parameter open-weight mixture-of-experts code model of July 2025, with 35 billion active parameters, 160 experts and a context of 262,144 tokens."
axis: architecture
source: "[[Qwen3-Coder model card]]"
locator: "Model Overview"
# Release
developer: Alibaba's Qwen team
released: "2025-07-22"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct/raw/main/config.json
# Size
parameters: 4.8e11
active-parameters: 3.5e10
layers: 62
width: 6144
ffn-width: 2560
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 151669
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: "grouped-query attention in all 62 layers"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 160
active-experts: 8
shared-experts: 0
routing:
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 7.5e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: 7.5T tokens with a 70% code ratio, with noisy data cleaned and rewritten by Qwen2.5-Coder
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Qwen3-Coder-480B-A35B** is an open-weight mixture-of-experts language model for code, released by Alibaba's Qwen team in July 2025 as Qwen3-Coder-480B-A35B-Instruct ([announcement](https://qwenlm.github.io/blog/qwen3-coder/), [model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct)). It has 480 billion parameters in all, of which 35 billion act on one token, in 62 blocks of width 6144 ([model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct), [configuration](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct/raw/main/config.json)). Each block has grouped-query attention with 96 query heads and 8 key and value heads of dimension 128, [[RoPE]], [[RMSNorm]], QK-norm, and a feed-forward block that is a mixture of 160 experts of width 2560, of which 8 act on a token, with no shared expert ([configuration](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct/raw/main/config.json); the Qwen3 report [[yang2025qwen3]] describes the family's grouped-query attention, SwiGLU, RoPE and RMSNorm). Its context is 262,144 tokens natively, extendable to one million with YaRN ([announcement](https://qwenlm.github.io/blog/qwen3-coder/), [model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct)). It is pretrained on 7.5 trillion tokens with a 70% code ratio, with Qwen2.5-Coder used to clean and rewrite noisy data, and post-trained with reinforcement learning on code tasks that are easy to verify and with long-horizon agentic reinforcement learning ([announcement](https://qwenlm.github.io/blog/qwen3-coder/)); the released model supports only the non-thinking mode and emits no reasoning blocks ([model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct)).

```quote
**Qwen3-480B-A35B-Instruct** has the following features:
- Type: Causal Language Models
- Training Stage: Pretraining & Post-training
- Number of Parameters: 480B in total and 35B activated
- Number of Layers: 62
- Number of Attention Heads (GQA): 96 for Q and 8 for KV
- Number of Experts: 160
- Number of Activated Experts: 8
- Context Length: **262,144 natively**.
```

## Remarks

- The entry's source is the model card of the released weights. The model card cites the Qwen3 Technical Report, whose Section 2 describes the architecture of the Qwen3 family and whose Table 2 lists the 30B and 235B mixture-of-experts models. The report does not describe this 480B variant; the numbers of the variant are those of the configuration file of the released weights, the model card and the announcement, and the report is cited only for the family's architecture.
- The numbers of the architecture are those of the configuration file of the released weights. It gives 62 layers, a hidden size of 6144, 96 query heads and 8 key and value heads of dimension 128, 160 experts with 8 active, a `vocab_size` of 151,936 and a longest position of 262,144. The [model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct) agrees on the 62 layers, the 96 query heads, the 8 key and value heads, the 160 experts with 8 active, and the context of 262,144 tokens.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 2560. The configuration's `intermediate_size` is 8192, the width of a dense feed-forward block, but `mlp_only_layers` is empty and `decoder_sparse_step` is 1, so all 62 blocks are mixture-of-experts blocks and `dense-layers` is 0.
- `shared-experts` is 0 because the configuration's `shared_expert_intermediate_size` is 0; the Qwen3 report says that the Qwen3 mixture-of-experts design excludes shared experts.
- The [model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct) and the [announcement](https://qwenlm.github.io/blog/qwen3-coder/) give 480B parameters in all and 35B active, rounded; the entry keeps the sources' numbers. The configuration does not give a parameter count.
- `vocabulary` is 151,669, the size of the Qwen tokenizer, which the Qwen3 report gives and the released tokenizer files confirm: `vocab.json` has 151,643 entries and `tokenizer_config.json` adds 26 tokens. The configuration's `vocab_size` is 151,936, the padded size of the embedding, as it is for the other Qwen3 models.
- The Qwen3 report [[yang2025qwen3]] describes the architecture of the Qwen3 dense models as grouped-query attention, SwiGLU, RoPE and RMSNorm with pre-normalization, with QK-norm, and says that the Qwen3 mixture-of-experts models share the same fundamental architecture. The entry follows that description for the components, and the configuration confirms the grouped-query attention (`num_key_value_heads` 8 against `num_attention_heads` 96), the SiLU gate (`hidden_act`), the RMSNorm (`rms_norm_eps`) and the QK-norm (`use_qk_norm`). It leaves `norm-placement` empty: the report states pre-normalization for the Qwen3 dense models and says the MoE models share the architecture, but no source states the placement for this 480B variant. The report's Table 2 is for the 30B and 235B models and gives 128 experts; the released configuration of this model gives 160, and the entry uses the configuration, which describes the released weights.
- The feed-forward activation is the SwiGLU operator; its gate is SiLU, which the configuration gives as `hidden_act`.
- The [announcement](https://qwenlm.github.io/blog/qwen3-coder/) gives the context as 256K tokens natively and 1M with extrapolation methods; the configuration's `max_position_embeddings` is 262,144, which is 256K, and `rope_scaling` is null.
- The [announcement](https://qwenlm.github.io/blog/qwen3-coder/) gives 7.5 trillion pretraining tokens with a 70% code ratio and says that Qwen2.5-Coder was used to clean and rewrite noisy data. It names no optimizer, no learning-rate schedule, no batch size and no training precision, and the model card names none either, so those properties are empty.
- The post-training scales reinforcement learning on code tasks that are easy to verify and adds long-horizon agentic reinforcement learning over 20,000 parallel environments. The announcement names no algorithm, so `post-training` is empty: the families that the property takes have no entry that the source names.
- `reasoning-mode` is `none` because the [model card](https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct) says that the model supports only the non-thinking mode and does not generate reasoning blocks.
- The [announcement](https://qwenlm.github.io/blog/qwen3-coder/) is dated 2025-07-22, the release date that `released` records. The Apache 2.0 licence is stated in the model card.
- The announcement's figure and its benchmark table are not used: the entry records what defines the model, not its scores.
