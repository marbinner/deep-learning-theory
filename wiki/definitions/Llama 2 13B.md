---
type: definition
kind: object
family: trained-model
summary: "Meta's 13-billion-parameter open-weight language model of July 2023, the middle released size of the Llama 2 family, pretrained on 2 trillion tokens with a 4096-token context and ordinary multi-head attention."
axis: architecture
source: "[[touvron2023llama2]]"
locator: "Sections 1, 2.1 and 2.2, Table 1"
# Release
developer: Meta
released: "2023-07"
open-weights: true
license: "Llama 2 Community License Agreement"
modalities: [text]
config:
# Size
parameters: 1.3e10
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary: 32000
context-length: 4096
tied-embeddings:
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
training-tokens: 2.0e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: 4M tokens
precision:
multi-token-prediction:
data: "A new mix of data from publicly available sources, which does not include data from Meta's products or services."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 2 13B** is Meta's open-weight autoregressive Transformer language model of 13 billion parameters, the middle released size of the Llama 2 family, pretrained on 2 trillion tokens of a new mix of publicly available data with a context length of 4096 tokens. It uses the standard Transformer architecture with pre-normalization by [[RMSNorm]], the [[SwiGLU]] activation and [[RoPE]] positional embeddings, and ordinary [[Multi-head attention]] in every layer, since grouped-query attention is used only by the 34B and 70B models. It was trained with the [[AdamW]] optimizer and a [[Cosine decay]] learning-rate schedule, with a global batch of 4M tokens, and its tokenizer has a vocabulary of 32k tokens.

```quote
We are releasing variants of Llama 2 with 7B, 13B, and 70B parameters. [...] We trained on 2 trillion tokens of data as this provides a good performance–cost trade-off, up-sampling the most factual sources in an effort to increase knowledge and dampen hallucinations. [...] We adopt most of the pretraining setting and model architecture from Llama 1. We use the standard transformer architecture (Vaswani et al., 2017), apply pre-normalization using RMSNorm (Zhang and Sennrich, 2019), use the SwiGLU activation function (Shazeer, 2020), and rotary positional embeddings (RoPE, Su et al. 2022). [...] We trained using the AdamW optimizer (Loshchilov and Hutter, 2017), with $\beta_{1}=0.9,\beta_{2}=0.95,\text{eps}=10^{-5}$. We use a cosine learning rate schedule, with warmup of 2000 steps, and decay final learning rate down to 10% of the peak learning rate. We use a weight decay of $0.1$ and gradient clipping of $1.0$.
```

## Remarks

- The report gives the model's size only as 13B in Table 1; the exact widths, layer count and head count are left empty here because this entry rests on the report and not on the released configuration file.
- The report describes the architecture of the Llama 2 family once in Section 2.2 and gives the per-size figures in Table 1; grouped-query attention is used by the 34B and 70B models, not by the 13B model.
