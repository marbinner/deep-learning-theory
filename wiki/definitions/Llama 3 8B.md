---
type: definition
kind: object
family: trained-model
summary: "Meta's 8-billion-parameter open-weight dense Transformer language model of April 2024, the smaller of the two models of the first Llama 3 release, pretrained on over 15 trillion tokens with grouped-query attention and an 8K-token context."
axis: architecture
source: "[[grattafiori2024llama]]"
locator: "Table 3; Section 3.2"
# Release
developer: Meta
released: "2024-04-18"
open-weights: true
license: "Llama 3 Community License"
modalities: [text]
config: https://huggingface.co/meta-llama/Meta-Llama-3-8B/raw/main/config.json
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
context-length: 8192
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
data: "A new mix of publicly available online data with a pretraining data cutoff of March 2023 for the 8B model, excluding Meta user data (from the model card); the report describes the corpus as about 15T multilingual tokens with knowledge until the end of 2023, a mix of roughly 50% general knowledge, 25% mathematical and reasoning, 17% code and 8% multilingual tokens, with a multilingual pipeline that categorizes documents into 176 languages."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3 8B** is Meta's open-weight, dense, decoder-only Transformer language model of April 2024, the smaller of the two models of the first Llama 3 release, trained to predict the next token on a corpus of about 15 trillion multilingual tokens with a context of 8,192 tokens. Its 32 blocks have a residual-stream width of 4,096 and a feed-forward block of width 14,336 with the [[SwiGLU]] activation; every block carries [[Grouped-query attention]] with 32 query heads and 8 key and value heads, positions are encoded by [[RoPE]] with a base frequency of 500,000, and the blocks are joined by [[Residual connection|residual connections]] under [[RMSNorm]] normalization. The tokenizer has 128,256 tokens, which the report rounds to 128K and Table 3 gives as 128,000, and the input and output embeddings are untied. The report that describes the Llama 3 herd gives the 8B architecture in Table 3 and notes that its results are for the Llama 3.1 models; the released configuration of the April 2024 weights gives the same depth, widths, head counts and activation, and the context length of 8,192 tokens, which the model card's family table rounds to 8K. The model card gives the release date of 18 April 2024, a custom commercial licence that its link names the Llama 3 Community License, text-only input with text and code output, a pretraining token count of 15T+ for the family and a knowledge cutoff of March 2023 for the 8B model ([[Llama 3 model card]]). The pretrained base model is released; the instruction-tuned variant is post-trained with supervised fine-tuning and reinforcement learning with human feedback ([[Llama 3 model card]]), and the report describes its post-training as rounds of supervised fine-tuning, rejection sampling and [[Direct preference optimization|direct preference optimization]] ([[grattafiori2024llama]], Sections 4.1–4.2).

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

- The numbers of the architecture are those of the configuration file of the released weights. The official file at `meta-llama/Meta-Llama-3-8B` is gated, so they were read from the public copy of the same file at `NousResearch/Meta-Llama-3-8B` on Hugging Face, which gives 32 layers, a hidden size of 4,096, an intermediate size of 14,336, 32 attention heads, 8 key and value heads, a vocabulary of 128,256 tokens, a maximum of 8,192 positions, untied embeddings, the SiLU gate of [[SwiGLU]], RMSNorm through `rms_norm_eps`, and a RoPE base of 500,000. The `config` property gives the address of the official file.
- The report says that all its results are for the Llama 3.1 models, which it calls Llama 3 throughout (Section 1), and its Table 3 gives the same 8B depth, width, feed-forward width, head counts, SwiGLU activation and RoPE base as the configuration of the April 2024 release. The report never states the context length of the 8B; its context figures are of the 405B model, which it pre-trained from the original 8K window to a final 128K (Sections 3.4.2 and 4.3.4), and the context of the Llama 3.1 8B is not in any source this entry cites. The 8,192 tokens of this entry are the configuration's `max_position_embeddings`; the model card's family table gives the rounded 8K, and its Model Architecture paragraph on GitHub says the model was trained on sequences of 8,192 tokens. The entry reads the architecture of the April 2024 weights from the configuration, and the description of the architecture and the pretraining corpus from the report.
- The model card gives the release date, the licence as a custom commercial licence at a link that names it the Llama 3 Community License (the licence document at that address gives the same name), the text input with text and code output, the context length of 8K tokens in its family table, the token count of 15T+ for the family, the data cutoff of March 2023 for the 8B model and the statement that no Meta user data is in the pretraining or fine-tuning data ([[Llama 3 model card]]). The exact 8,192 tokens are the configuration's `max_position_embeddings`; the Model Architecture paragraph of the card on GitHub also states that the model was trained on sequences of 8,192 tokens, a sentence the page of the gated Hugging Face repository does not carry. The report gives the corpus as about 15T multilingual tokens and the mix as roughly 50% general knowledge, 25% mathematical and reasoning, 17% code and 8% multilingual tokens, and says that the data contain knowledge until the end of 2023 (Sections 1 and 3.1).
- The schema defines `modalities` as what a model takes as input, so the property holds the card's input line, text only; the card's output line, that the models generate text and code, belongs to the body, which names it where it lists what the card gives.
- The report gives the full pretraining recipe only for the 405B model, with [[AdamW]], a linear warm-up and a [[Cosine decay|cosine decay]], and says that the 8B and 70B models use a similar recipe (Section 3.4). It never names the optimizer or the learning-rate schedule of the 8B model, and Table 3 gives only its peak learning rate, so `optimizer` and `schedule` are left empty. It also leaves `batch-size` and `precision` empty because the report gives no batch-size schedule or training number format for the 8B model, and the configuration's `torch_dtype` of bfloat16 describes the stored weights, not the precision of training.
- The report does not state the head dimension, where the normalization stands relative to each block, or any query-key normalization, and the configuration has no key for them, so `head-dimension`, `norm-placement` and `qk-norm` are left empty. The width of 4,096 over 32 query heads would give a head dimension of 128, but no source states it.
- The model is dense: every parameter acts on every token, and the report chose a standard dense Transformer over a mixture of experts to maximize training stability (Section 1). The entry leaves `active-parameters` to the 8 billion of `parameters` rather than repeat it, and leaves the expert and routing properties empty because there is no mixture-of-experts layer.
- The report states that pre-training is next-token prediction (Section 1) and never mentions a multi-token-prediction objective, so the entry sets `multi-token-prediction: false` as the sibling entries of the Llama 3 family do. The report likewise gives no separate training objective for the 8B beyond next-token prediction.
- `post-training` is left empty because the released repository named in the summary is the pretrained base model; the post-training of the report and the model card produces the separate Instruct checkpoint. The wiki has no entry for supervised fine-tuning, rejection sampling or reinforcement learning from human feedback that the property could take, and [[Direct preference optimization]] is named in the body but belongs to the Instruct variant, not to this checkpoint.
- The model card gives the parameter count only as 8B, so `parameters` is the rounded 8 billion of the source and not an exact count of the released tensors; the report's Table 3 also labels the size 8B.
