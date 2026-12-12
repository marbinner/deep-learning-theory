---
type: definition
kind: object
family: trained-model
summary: "Meta's 70-billion-parameter open-weight language model of July 2023, the largest released member of the Llama 2 family, pretrained on 2 trillion tokens with grouped-query attention."
axis: architecture
source: "[[touvron2023llama2]]"
locator: "Sections 2.1 and 2.2, Table 1"
# Release
developer: Meta
released: "2023-07"
open-weights: true
license: "Llama 2 Community License Agreement"
modalities: [text]
config: https://huggingface.co/meta-llama/Llama-2-70b-hf/raw/main/config.json
# Size
parameters: 7.0e10
active-parameters:
layers: 80
width: 8192
ffn-width: 28672
head-dimension:
attention-heads: 64
key-value-heads: 8
vocabulary: 32000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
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

**Llama 2 70B** is Meta's open-weight autoregressive Transformer language model of 70 billion parameters, the largest released size of the Llama 2 family, pretrained on 2 trillion tokens of a new mix of publicly available data with a context length doubled to 4096 tokens and grouped-query attention, in which 64 query heads share 8 key and value heads. It keeps the pre-training setting and architecture of Llama 1, with the standard transformer architecture, pre-normalization by [[RMSNorm]], the [[SwiGLU]] activation and [[RoPE]] rotary position embeddings; it was trained with the [[AdamW]] optimizer on a [[Cosine decay]] learning-rate schedule with 2000 warmup steps, decaying the final rate to 10% of the peak, and with weight decay 0.1 and gradient clipping 1.0. The report gives the parameter count only as 70B and describes the architecture in prose; the numbers of the blocks, the widths and the heads are read from the published `config.json` of the released weights, whose keys are `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads` and `tie_word_embeddings`; the report itself gives the vocabulary of 32k tokens and the context length of 4096 tokens (Table 1 gives it as 4k). Where the report and the configuration differ, the configuration describes the released weights.

```quote
We adopt most of the pretraining setting and model architecture from Llama 1. We use the standard transformer architecture (Vaswani et al., 2017), apply pre-normalization using RMSNorm (Zhang and Sennrich, 2019), use the SwiGLU activation function (Shazeer, 2020), and rotary positional embeddings (RoPE, Su et al. 2022). The primary architectural differences from Llama 1 include increased context length and grouped-query attention (GQA). [...] Llama 2, an updated version of Llama 1, trained on a new mix of publicly available data. We also increased the size of the pretraining corpus by 40%, doubled the context length of the model, and adopted grouped-query attention (Ainslie et al., 2023). We are releasing variants of Llama 2 with 7B, 13B, and 70B parameters.
```

## Remarks

- The report also names the tokenizer as the byte-pair encoding of Llama 1, with numbers split into individual digits and unknown UTF-8 characters decomposed into bytes (Section 2.2).
- The report gives the parameter count only as 70B and describes the architecture in prose; the block count, widths and head counts above are read from the published `config.json` of the released weights on Hugging Face, which the note links in `config`, while the report itself gives the vocabulary of 32k tokens and the context length of 4096 tokens (Table 1 gives it as 4k). The model card of that repository gives the release date of July 2023 and the Llama 2 Community License Agreement.
- The report says it applies pre-normalization using RMSNorm and says nothing about any other normalization, so `norm-placement` is `pre` from the term "pre-normalization".
- The report describes the 34B variant, which it trained but did not release, and the Llama 2-Chat variants, which are the same architecture fine-tuned for dialogue; those fine-tuned models are released as separate checkpoints and the entry describes the pretrained model.
- The report does not name the training precision, so `precision` is left empty, although the released weights are stored in float16; it also does not state whether the model predicts more than the next token, so `multi-token-prediction` is left empty.
- The post-training methods of the family — supervised fine-tuning, then RLHF with rejection sampling and Proximal Policy Optimization — belong to the Llama 2-Chat checkpoints, not to this pretrained model, so `post-training` is left empty. The wiki has no entry for supervised fine-tuning or rejection sampling that `post-training` could take.
- The `head-dimension` property is left empty: the configuration has no key for it, although $8192/64 = 128$ follows from the width and the number of query heads.
- The model is dense: it has no mixture-of-experts layer, and the report states no count of experts, so the expert properties are left empty and every parameter acts on every token; the entry leaves `active-parameters` to the 70 billion of `parameters` rather than repeat it.
