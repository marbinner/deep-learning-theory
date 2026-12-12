---
type: definition
kind: object
family: trained-model
summary: "AI21 Labs's 398-billion-parameter hybrid Transformer-Mamba mixture-of-experts language model, with 94 billion active parameters and a 256K-token context."
axis: architecture
source: "[[jamba2024jamba]]"
locator: "Section 2"
# Release
developer: AI21 Labs
released: "2024-08"
open-weights: true
license: Jamba Open Model License
modalities: text
config: https://huggingface.co/ai21labs/AI21-Jamba-Large-1.5/raw/main/config.json
# Size
parameters: 3.98e11
active-parameters: 9.4e10
layers: 72
width: 8192
ffn-width: 24576
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 65536
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba]]", "[[Grouped-query attention]]"]
layer-pattern: "9 blocks of 8 layers: 1 attention : 7 Mamba"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 16
active-experts: 2
shared-experts:
routing:
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision: bf16
multi-token-prediction:
data: "An in-house dataset last updated in March 2024, a mixture of publicly available web documents, code, books and scientific articles, with multilingual data emphasizing English, Spanish, French, Portuguese, Italian, Dutch, German, Arabic and Hebrew."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Jamba 1.5 Large** is AI21 Labs's instruction-tuned hybrid Transformer-Mamba mixture-of-experts decoder language model with 398 billion parameters in all, of which 94 billion act on a token. It stacks 9 Jamba blocks of 8 layers, 72 layers in all, in which one attention layer follows every seven Mamba layers, and replaces the feed-forward block by a mixture of 16 experts on every other layer, of which the top 2 act on each token. Its residual stream is 8192 wide, its attention has 64 query heads and 8 key-value heads, and it has an effective context length of 256K tokens. As in the original [[Jamba]] ([[lieber2024jamba]]), its feed-forward blocks use [[SwiGLU]], its Mamba layers apply [[RMSNorm]], its attention is grouped-query, it has a 64K-token vocabulary, and it adds no explicit positional information. It was pretrained on an in-house dataset of web documents, code, books and scientific articles last updated in March 2024, and post-trained by supervised fine-tuning on conversational, skill-specific and long-context data.

```quote
Jamba-1.5-Large is based on Jamba [24], our hybrid decoder architecture that mixes Transformer layers [36] with Mamba layers [13], a state-space model (SSM) [15, 14], in addition to a mixture-of-experts (MoE) module [34, 8]. [...] Jamba-1.5-Large follows the same Jamba structure but with a larger capacity. It has 94B active parameters and 398B total parameters. It has $9$ blocks, with each block having the following specs: [...] $l=8$ layers in each block. [...] $a:m=1:7$ ratio of attention-to-Mamba layers. [...] MoE is used instead of a single MLP every $e=2$ layers. There are $n=16$ experts, and we select the top $K=2$ at each token. [...] The hidden state dimensionality is $8192$. [...] The number of attention query heads is $64$ and the number of KV heads is $8$.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights. The Hugging Face repository is gated, so the file was read from its mirror at [ModelScope](https://modelscope.cn/models/ai21labs/AI21-Jamba-Large-1.5); it agrees with Section 2 of the report on the 9 blocks of 8 layers, the 1:7 ratio, the 16 experts with top 2, the width of 8192, the 64 query heads and the 8 key-value heads. The configuration also gives `num_hidden_layers` 72, `intermediate_size` 24576, `vocab_size` 65536, `max_position_embeddings` 262144 and `tie_word_embeddings` false.
- The report gives 398 billion total and 94 billion active parameters. The Hugging Face model page counts 399 billion parameters; the entry uses the report's figures.
- The configuration places attention at layers 4, 12, ..., 68 (`attn_layer_offset` 4, `attn_layer_period` 8) and experts on the odd layers (`expert_layer_offset` 1, `expert_layer_period` 2), so there are 9 attention and 63 Mamba layers and 36 mixture-of-experts and 36 dense feed-forward blocks. `dense-layers` is 1, the length of the initial dense prefix, not the number of dense blocks.
- The report does not disclose the number of pretraining tokens, the optimizer, the learning-rate schedule, the batch size, or whether the model is trained to predict more than the next token; those properties are left empty.
- The Jamba-1.5 report states that the top 2 of 16 experts are selected at each token, but not how the router scores them; the original Jamba report states the same top-2 selection, with load balancing for the MoE; `routing` is left empty for want of the scoring rule.
- The positional-encoding property names [[NoPE]], the catalogue entry for the absence of positional encoding; the original Jamba report says that no explicit positional information is used.
- No entry of the post-training families describes supervised fine-tuning, so `post-training` is left empty.
- The report does not state whether queries and keys are normalized, where the normalization stands relative to each block, or which connection the blocks use; `qk-norm`, `norm-placement` and `connection` are left empty.
- `head-dimension` is the width of 8192 divided by the 64 query heads.
