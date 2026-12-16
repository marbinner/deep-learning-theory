---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 14-billion-parameter open-weight language model of the first Qwen series, a modified LLaMA-style Transformer with RoPE, RMSNorm and SwiGLU, pretrained on 3.0T tokens."
axis: architecture
source: "[[bai2023qwen]]"
locator: "Sections 2.1, 2.3 and 2.4, Table 1"
# Release
developer: "Alibaba's Qwen team"
released:
open-weights: true
license:
modalities: [text]
config:
# Size
parameters: 1.4e10
active-parameters:
layers: 40
width: 5120
ffn-width:
head-dimension:
attention-heads: 40
key-value-heads:
vocabulary:
context-length: 2048
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3.0e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: 4M tokens
precision: bf16
multi-token-prediction:
data: "A multilingual corpus of up to three trillion tokens of public web documents, encyclopedias, books and code, with quality filtering, deduplication and high-quality instruction data."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Qwen-14B** is the 14-billion-parameter base language model of the first Qwen series of Alibaba Cloud's Qwen team, pretrained on 3.0 trillion tokens of a multilingual corpus of up to three trillion tokens. Its architecture is a modified LLaMA-style Transformer with untied embeddings, [[RoPE]], pre-normalization by [[RMSNorm]], [[SwiGLU]] activation, biases kept in the QKV layer of attention and ordinary [[Multi-head attention]]; it has 40 layers of width 5120 and 40 attention heads, is trained with a context length of 2048 tokens, and uses the [[AdamW]] optimizer with a cosine learning-rate schedule and BFloat16 mixed precision.

```quote
Finally, we have built a dataset of up to $3$ trillion tokens. [...] Qwen is designed using a modified version of the Transformer architecture. [...] We have chosen RoPE (Rotary Positional Embedding) (Su et al., 2021) as our preferred option for incorporating positional information into our model. [...] We have selected SwiGLU (Shazeer, 2020) as our activation function, a combination of Swish (Ramachandran et al., 2017) and Gated Linear Unit (Dauphin et al., 2017). [...] 14B 5120 40 40 $3.0\times 10^{-4}$ 4M 3.0T
```

## Remarks

- Table 1 of the report gives the 14B model hidden size 5120, 40 heads, 40 layers, peak learning rate $3.0\times 10^{-4}$, a batch of 4M tokens and 3.0T training tokens; Section 2.4 gives the training context of 2048 tokens.
- The report gives the architecture of the Qwen series once in Section 2.3; the configuration file of the released weights and the exact feed-forward width are not used in this entry.
