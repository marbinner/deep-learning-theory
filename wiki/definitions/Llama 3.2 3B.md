---
type: definition
kind: object
family: trained-model
summary: "Meta's 3-billion-parameter open-weight text-only language model of September 2024, pruned from Llama 3.1 8B and distilled from Llama 3.1 8B and 70B, on Hugging Face as meta-llama/Llama-3.2-3B."
axis: architecture
source: "[[Llama 3.2 model card]]"
locator: "the configuration file of the released weights (`config`) for the dimensions; Model Information and Training Data for the release, the pruning and distillation and the pretraining"
# Release
developer: Meta
released: "2024-09-25"
open-weights: true
license: "Llama 3.2 Community License"
modalities: [text]
config: https://huggingface.co/meta-llama/Llama-3.2-3B/raw/main/config.json
# Size
parameters: 3212749824
active-parameters:
layers: 28
width: 3072
ffn-width: 8192
head-dimension: 128
attention-heads: 24
key-value-heads: 8
vocabulary: 128256
context-length: 131072
tied-embeddings: true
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
training-tokens: 9e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A new mix of publicly available online data with a pretraining data cutoff of December 2023."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.2 3B** is a dense Transformer language model trained for next-token prediction, released with open weights by Meta on 25 September 2024 ([the model card](https://huggingface.co/meta-llama/Llama-3.2-3B)) as one of the two text-only models of the Llama 3.2 collection and made to fit on edge and mobile devices. It was made by structured pruning in a single shot from Llama 3.1 8B ([the announcement](https://ai.meta.com/blog/llama-3-2-connect-2024-vision-edge-mobile-devices/)), and logits from Llama 3.1 8B and Llama 3.1 70B were used as token-level targets in pretraining, with knowledge distillation after pruning to recover performance. It has 28 blocks of width 3,072, each with [[Grouped-query attention]]: 24 query heads and 8 key and value heads of dimension 128, so that three query heads share each key and value head. The feed-forward block is a [[SwiGLU]] gated linear unit of width 8,192, the blocks are normalized by [[RMSNorm]] and joined by [[Residual connection|residual connections]], and positions enter through [[RoPE]] with a base frequency of 500,000 and the Llama 3 rope scaling of the released configuration. The input embedding and the output layer share their weights over a vocabulary of 128,256 tokens (the released configuration gives this; Table 3 of [[grattafiori2024llama]], which shows the 8B, 70B and 405B models of Llama 3, gives 128,000), and the model is made for a context of 131,072 tokens (128K). It was pretrained on up to 9 trillion tokens of a new mix of publicly available online data with a cutoff of December 2023, and the released repository is the pretrained base model; the instruction-tuned versions are post-trained with supervised fine-tuning, rejection sampling and direct preference optimization.

```quote
The Llama 3.2 collection of multilingual large language models (LLMs) is a collection of pretrained and instruction-tuned generative models in 1B and 3B sizes (text in/text out). [...] Llama 3.2 is an auto-regressive language model that uses an optimized transformer architecture. The tuned versions use supervised fine-tuning (SFT) and reinforcement learning with human feedback (RLHF) to align with human preferences for helpfulness and safety. [...] All model versions use Grouped-Query Attention (GQA) for improved inference scalability.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights: `num_hidden_layers` 28, `hidden_size` 3,072, `intermediate_size` 8,192, `head_dim` 128, `num_attention_heads` 24, `num_key_value_heads` 8, `vocab_size` 128,256, `max_position_embeddings` 131,072, `tie_word_embeddings` true, `hidden_act` `silu`, `rms_norm_eps` $10^{-5}$, `rope_theta` 500,000 and `rope_scaling` of type `llama3` with factor 32 and original context 8,192. The official repository is gated, so the file was read from the public copies `unsloth/Llama-3.2-3B` and `NousResearch/Hermes-3-Llama-3.2-3B`, which agree on every key the entry uses; `config` gives the official address.
- The parameter count is the total that the safetensors metadata of the released checkpoint reports, 3,212,749,824, and it agrees with the sum over the configuration: 128,256 $\times$ 3,072 embedding parameters, 28 blocks of four attention projections, three feed-forward projections, two RMSNorm vectors, and a final RMSNorm of 3,072. The model card gives the count as 3B (3.21B).
- The model card gives the pretraining corpus as up to 9 trillion tokens, so `training-tokens` is the upper bound it states.
- The model card gives no pretraining optimizer, learning-rate schedule, batch size or training precision for the 3B model, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The 460k GPU hours of H100-80GB time that the card reports for the 3B model are a measure of the run, not one of these properties.
- The released repository is the pretrained base model. The card and the announcement describe the post-training of the instruction-tuned versions, several rounds of supervised fine-tuning, rejection sampling and direct preference optimization, which are separate checkpoints; the entry therefore leaves `post-training` empty and the body names the recipe.
- The model card says that logits from Llama 3.1 8B and Llama 3.1 70B were used as token-level targets. `distilled-from` takes one entry of the family, the wiki has an entry for Llama 3.1 8B and none for Llama 3.1 70B, so the property is left empty and the body names both teachers.
- The report of the Llama 3 family gives the architecture of Llama 3.1 8B as a standard dense Transformer with grouped-query attention, the SwiGLU activation and RoPE, and the entry uses it for the components that the pruned 3B model keeps; the report does not describe Llama 3.2 itself. The configuration's `rms_norm_eps` gives the normalization as RMSNorm, and its `hidden_act` of `silu` is the activation inside the SwiGLU gate.
- The report does not state where the normalization stands relative to each block, and it describes no query-key normalization, so `norm-placement` and `qk-norm` are left empty.
- The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty.
- The model card gives the release date as 25 September 2024, the licence as the Llama 3.2 Community License, the developer as Meta, text input and multilingual text and code output, and the pretraining data as a new mix of publicly available online data with a cutoff of December 2023. The entry gives `modalities` as text, the input modality.
- The card does not state whether the model is trained to predict more than the next token, so `multi-token-prediction` is left empty.
