---
type: definition
kind: object
family: trained-model
summary: "Meta's 8-billion-parameter dense Transformer language model trained for next-token prediction, released with open weights, with grouped-query attention, a 128,256-token vocabulary (128,000 in Table 3) and a 131,072-token context."
axis: architecture
source: "[[grattafiori2024llama]]"
locator: "Table 3; Section 3.2"
# Release
developer: Meta
released: "2024-07-23"
open-weights: true
license: "Llama 3.1 Community License"
modalities: text
config: https://huggingface.co/NousResearch/Meta-Llama-3.1-8B/raw/main/config.json
# Size
parameters: 8e9
active-parameters:
layers: 32
width: 4096
ffn-width: 14336
head-dimension:
attention-heads: 32
key-value-heads: 8
vocabulary: 128256
context-length: 131072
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.5e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: false
data: "A new mix of publicly available online data with a pretraining data cutoff of December 2023 (from the model card): roughly 50% general knowledge, 25% mathematical and reasoning, 17% code and 8% multilingual tokens; the multilingual pipeline categorizes documents into 176 languages."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.1 8B** is a dense Transformer language model trained for next-token prediction, released by Meta with open weights, the smallest of the Llama 3.1 herd of 8B, 70B and 405B models. Its 32 blocks use [[Grouped-query attention]] with 32 query heads and 8 key and value heads, [[RoPE|rotary position embeddings]] with a base frequency of 500,000, and a [[SwiGLU]] feed-forward block of width 14,336; the residual stream has width 4,096; the released configuration gives [[RMSNorm]] normalization through its `rms_norm_eps` key, a vocabulary of 128,256 tokens (Table 3 gives 128,000) and a context of 131,072 tokens. It was pretrained on about 15 trillion multilingual tokens, with a data mix of roughly half general knowledge and a quarter mathematical and reasoning text, and the report gives the pre-training recipe of the 405B model as [[AdamW]] with a linear warm-up and a [[Cosine decay|cosine decay]] and says that the 8B and 70B models use a similar recipe. The released repository holds the pretrained base model; the instruction-tuned variant, Llama 3.1 8B Instruct, is post-trained by supervised fine-tuning and [[Direct preference optimization|direct preference optimization]].

```quote
Llama 3 uses a standard, dense Transformer architecture (Vaswani et al., 2017).
It does not deviate significantly from Llama and Llama 2 (Touvron et al., 2023a; Touvron et al., 2023b) in terms of model architecture; our performance gains are primarily driven by improvements in data quality and diversity as well as by increased training scale.
[...]
We use grouped query attention (GQA; Ainslie et al. (2023)) with 8 key-value heads to improve inference speed and to reduce the size of key-value caches during decoding.
[...]
We use a vocabulary with 128K tokens.
[...]
We increase the RoPE base frequency hyperparameter to 500,000.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, a public copy of the configuration of the gated `meta-llama/Llama-3.1-8B` repository. It agrees with Table 3 of the report on the depth of 32, the width of 4,096, the feed-forward width of 14,336, the 32 attention heads and the 8 key-value heads. It gives the vocabulary of 128,256 tokens, which Table 3 rounds to 128,000 and the text to 128K, the context length of 131,072 tokens, and the untied input and output embeddings, which the report does not state. The configuration key `rms_norm_eps` gives the normalization as RMSNorm.
- The report does not give the head dimension; the configuration's width of 4,096 over 32 query heads gives 128, which the entry leaves out because no source states it.
- The report gives the pre-training recipe for the 405B model and says that the 8B and 70B models use a similar recipe. It gives the optimizer, the learning-rate schedule, the batch-size schedule and the training precision only for the 405B model, so the entry leaves `optimizer`, `schedule`, `batch-size` and `precision` empty. The report gives the corpus as about 15T tokens and the model card gives the token count as 15T+, so the entry gives 15e12.
- The report does not state where the normalization stands relative to each block, so the entry leaves `norm-placement` empty. It describes no query-key normalization, and the entry leaves `qk-norm` empty.
- The released repository is the pretrained base model. The report's post-training, supervised fine-tuning followed by direct preference optimization, produces the Instruct variant, which is a separate repository; the entry therefore leaves `post-training` empty and the body names the variant. The wiki has no entry for supervised fine-tuning that the property can take, and direct preference optimization is planned but not written.
- The model card of `meta-llama/Llama-3.1-8B`, read in the public copy at `NousResearch/Meta-Llama-3.1-8B`, gives the release date of 23 July 2024, the Llama 3.1 Community License, text input and output, a context length of 128K, a pretraining data cutoff of December 2023, a token count of 15T+ and the architecture as an autoregressive Transformer with grouped-query attention. The report says that all its results are for the Llama 3.1 models, which it calls Llama 3.
