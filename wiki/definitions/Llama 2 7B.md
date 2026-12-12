---
type: definition
kind: object
family: trained-model
summary: "Meta's 7-billion-parameter open-weight language model of July 2023, on Hugging Face as meta-llama/Llama-2-7b-hf, the smallest released member of the Llama 2 family, pretrained on 2 trillion tokens with a 4096-token context."
axis: architecture
source: "[[touvron2023llama2]]"
locator: "Sections 2.1 and 2.2, Table 1"
# Release
developer: Meta
released: "2023-07"
open-weights: true
license: "Llama 2 Community License Agreement"
modalities: [text]
config: https://huggingface.co/meta-llama/Llama-2-7b-hf/raw/main/config.json
# Size
parameters: 7.0e9
active-parameters:
layers: 32
width: 4096
ffn-width: 11008
head-dimension:
attention-heads: 32
key-value-heads: 32
vocabulary: 32000
context-length: 4096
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
training-tokens: 2.0e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: 4M tokens
precision:
multi-token-prediction: false
data: "A new mix of data from publicly available sources, which does not include data from Meta's products or services."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 2 7B** is Meta's open-weight autoregressive Transformer language model of 7 billion parameters, the smallest released size of the Llama 2 family, pretrained on 2 trillion tokens of a new mix of publicly available data with the context length doubled to 4096 tokens. It adopts most of the pre-training setting and model architecture of Llama 1: the standard transformer architecture with pre-normalization by [[RMSNorm]], the [[SwiGLU]] activation and [[RoPE]] rotary position embeddings, and it uses ordinary [[Multi-head attention]] in every layer, with 32 query heads and 32 key and value heads, since the grouped-query attention of the family is used only by the 34B and 70B models. It was trained with the [[AdamW]] optimizer on a [[Cosine decay]] learning-rate schedule with 2000 warmup steps, decaying the final learning rate to 10% of the peak, with weight decay 0.1, gradient clipping 1.0 and a global batch of 4M tokens. The report gives the parameter count only as 7B and describes the architecture in prose; the numbers of the blocks, the widths and the heads are read from the published `config.json` of the released weights, whose keys are `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `vocab_size`, `max_position_embeddings` and `tie_word_embeddings`. The report gives the context length as 4k tokens (Table 1) and the vocabulary as 32k (Section 2.2), and the configuration agrees with both.

```quote
We adopt most of the pretraining setting and model architecture from Llama 1. We use the standard transformer architecture (Vaswani et al., 2017), apply pre-normalization using RMSNorm (Zhang and Sennrich, 2019), use the SwiGLU activation function (Shazeer, 2020), and rotary positional embeddings (RoPE, Su et al. 2022). The primary architectural differences from Llama 1 include increased context length and grouped-query attention (GQA). [...] Our training corpus includes a new mix of data from publicly available sources, which does not include data from Meta’s products or services. [...] We trained on 2 trillion tokens of data as this provides a good performance–cost trade-off, up-sampling the most factual sources in an effort to increase knowledge and dampen hallucinations. [...] All models are trained with a global batch-size of 4M tokens. Bigger models — 34B and 70B — use Grouped-Query Attention (GQA) for improved inference scalability.
```

## Remarks

- The report names the tokenizer as the byte-pair encoding of Llama 1, with numbers split into individual digits and unknown UTF-8 characters decomposed into bytes, and a vocabulary of 32k tokens (Section 2.2).
- The report states the size only as 7B. The widths, block count, vocabulary and untied embeddings of the configuration give 6,738,415,616 trained parameters, and the `safetensors` metadata of the released checkpoint counts 6,738,417,664 stored values, 2,048 more than that; the entry keeps the report's figure of 7 billion in `parameters`, as the sibling entry for [[Llama 2 70B]] does.
- The repository `meta-llama/Llama-2-7b-hf` is gated on Hugging Face, so the configuration file named in `config` is not readable without accepting the licence. The values above were read from a public mirror of the same `config.json`, and they agree with the report where the report states them: a 4k context, a 32k vocabulary and no grouped-query attention for the 7B.
- `norm-placement` is `pre` from the report's term "pre-normalization".
- `connection` is the residual connection of the "standard transformer architecture" that the report cites (Vaswani et al., 2017); the report does not describe the blocks further.
- `multi-token-prediction` is `false` from the paper's statement in Section 5 that the training is "solely based on next-token prediction".
- The `head-dimension` property is left empty: the configuration has no key for it, although $4096/32 = 128$ follows from the width and the number of query heads.
- `qk-norm` is left empty: neither the report nor the configuration mentions a normalization of the queries and keys before their product.
- `precision` is left empty: the report does not state the precision of training, and `torch_dtype` in the configuration is the storage type of the released weights (float16), not the training precision.
- The model is dense: it has no mixture-of-experts layer, and the report states no count of experts, so the expert properties are left empty and every parameter acts on every token; `active-parameters` is left empty rather than repeat the 7 billion of `parameters`.
- The entry describes the pretrained model. The Llama 2-Chat checkpoints are the same architecture fine-tuned for dialogue, with supervised fine-tuning and then RLHF with rejection sampling and Proximal Policy Optimization, so `post-training` is left empty; the wiki has no entry for supervised fine-tuning or rejection sampling that it could take.
- `layer-pattern` is left empty because every layer has the same token mixer. The report describes no reasoning mode and no model that this one was distilled from, so `reasoning-mode` and `distilled-from` are left empty.
