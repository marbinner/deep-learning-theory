---
type: definition
kind: object
family: trained-model
summary: "Meta's 70-billion-parameter dense Transformer language model of July 2024, pretrained on about 15T tokens, with grouped-query attention and a context of up to 131,072 tokens."
axis: architecture
source: "[[grattafiori2024llama]]"
locator: "Table 3; Sections 3.2 and 3.4.2"
# Release
developer: Meta
released: "2024-07-23"
open-weights: true
license: "Llama 3.1 Community License"
modalities: text
config: https://huggingface.co/meta-llama/Llama-3.1-70B/raw/main/config.json
# Size
parameters: 7.0e10
active-parameters:
layers: 80
width: 8192
ffn-width: 28672
head-dimension:
attention-heads: 64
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
multi-token-prediction:
data: "A new mix of publicly available online data with a pretraining data cutoff of December 2023 (from the model card); the report describes the corpus as about 15T multilingual tokens."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.1 70B** is Meta's open-weight dense Transformer language model, released on 23 July 2024 as the middle member of the Llama 3.1 herd of 8B, 70B and 405B models and trained for next-token prediction. It has 80 blocks of residual-stream width 8,192, each with [[Grouped-query attention]] with 64 query heads and 8 key and value heads and a feed-forward block of width 28,672 under the [[SwiGLU]] activation, the blocks are normalized by [[RMSNorm]] and joined by [[Residual connection|residual connections]], and positions are encoded by [[RoPE]] with a base frequency of 500,000 and a scaling in the released configuration that extends the pretrained 8,192-token context to a maximum of 131,072 tokens. The tokenizer has 128,256 tokens (the report's Table 3 gives 128,000) and the input and output embeddings are untied. It was pretrained on about 15 trillion tokens of a new mix of publicly available online data with a cutoff of December 2023; the report gives the pre-training recipe in full only for the 405B model and says the 8B and 70B models use similar recipes, and the released repository holds the pretrained base model, whose instruction-tuned variant Llama 3.1 70B Instruct is post-trained with supervised fine-tuning and reinforcement learning with human feedback.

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

- The report describes the Llama 3 herd and says that all its results are for the Llama 3.1 models, which it calls Llama 3 throughout (Table 1); the entry therefore reads the architecture and the pretraining from [[grattafiori2024llama]]. Its Table 3 gives the 70B model 80 layers, a model dimension of 8,192, an FFN dimension of 28,672, 64 attention heads, 8 key/value heads, the SwiGLU activation and RoPE with $\theta=500,000$, and the configuration of the released weights gives the same numbers.
- The numbers of the architecture are those of the configuration file of the released weights. The official `config.json` at `meta-llama/Llama-3.1-70B` is gated, so they were read from the public copy of the same file at `NousResearch/Meta-Llama-3.1-70B` on Hugging Face, which gives 80 layers (`num_hidden_layers`), a hidden size of 8,192, an intermediate size of 28,672, 64 attention heads, 8 key and value heads, a vocabulary of 128,256 tokens, a maximum of 131,072 positions, untied embeddings, the SiLU gate of [[SwiGLU]], RMSNorm through `rms_norm_eps`, and a RoPE base of 500,000 with `rope_scaling` of type `llama3` and factor 8 over the `original_max_position_embeddings` of 8,192, which is how the released weights reach a context of 131,072 tokens. The `config` property gives the address of the official file. The configuration and the report agree on every architectural key they both state; the configuration gives the vocabulary of 128,256 tokens where Table 3 gives 128,000, and the entry follows the configuration because it describes the released weights.
- The model card of the released weights gives the release date of 23 July 2024, the Llama 3.1 Community License, multilingual text input and text and code output, a context length of 128k, grouped-query attention, a pretraining token count of 15T+, a data cutoff of December 2023 and the description of the model as an auto-regressive language model that uses an optimized transformer architecture; it says the fine-tuning data include over 25M synthetically generated examples. The report gives the corpus as about 15T multilingual tokens and gives the context of up to 128K tokens as the outcome of a long-context pre-training stage (Section 3.4.2); the entry gives the token count as 1.5e13, as the sibling entries do, from "about 15T".
- The report gives the head dimension nowhere, and the configuration has no key for it; the width of 8,192 over 64 query heads would give 128, but no source states it, so `head-dimension` is left empty. The report does not state where the normalization stands relative to each block, so `norm-placement` is left empty. Neither source describes a query-key normalization, and the entry leaves `qk-norm` empty.
- The model is dense: the report chose a standard dense Transformer over a mixture of experts to maximize training stability, and the configuration has no mixture-of-experts keys. The entry leaves `active-parameters` to the 70 billion of `parameters` rather than repeat it, and leaves the expert and routing properties empty because there is no mixture-of-experts layer.
- The report gives the full pre-training recipe only for the 405B model and says that the 8B and 70B models use similar recipes (Section 3.4); it names the optimizer and the schedule only for the 405B, so `optimizer` and `schedule` are left empty. It gives no batch-size schedule or training number format for the 70B model, so `batch-size` and `precision` are left empty; the configuration's `torch_dtype` of bfloat16 describes the stored weights, not the precision of training.
- Neither the report nor the model card states whether this checkpoint is trained to predict more than the next token, so `multi-token-prediction` is left empty.
- `post-training` is left empty because the released repository named in the summary is the pretrained base model; the post-training of the report and the model card produces the separate Llama 3.1 70B Instruct checkpoint. The report describes its post-training as rounds of supervised fine-tuning, rejection sampling and [[Direct preference optimization|direct preference optimization]] (Sections 4.1–4.2) and says the flagship model was used to improve the quality of the smaller models during post-training (Section 1); the model card describes the tuned versions as using supervised fine-tuning and reinforcement learning with human feedback. The wiki has no entry for supervised fine-tuning or rejection sampling that the property could take.
- The report gives no statement about reasoning before an answer, so `reasoning-mode` is left empty; it names no model from which the 70B checkpoint was distilled, so `distilled-from` is left empty.
- The model card gives the parameter count only as 70B (and the page of the release counts 71B parameters in BF16 safetensors), so `parameters` is the rounded 70 billion of the source and not an exact count of the released tensors; Table 3 of the report also labels the size 70B.
