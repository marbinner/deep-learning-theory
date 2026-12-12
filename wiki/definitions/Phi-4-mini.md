---
type: definition
kind: object
family: trained-model
summary: "Microsoft's 3.8-billion-parameter open-weight language model of February 2025, with a 200K vocabulary, grouped-query attention, a 128K context reached by LongRoPE, and post-training with SFT and DPO."
axis: architecture
source: "[[abouelenin2025phi4mini]]"
locator: "Sections 2, 2.1 and 3.1.1; the configuration and modelling file of the released weights; the model card (`microsoft2025phi`)"
# Release
developer: Microsoft
released: "2025-02"
open-weights: yes
license: MIT
modalities: [text]
config: https://huggingface.co/microsoft/Phi-4-mini-instruct/raw/main/config.json
# Size
parameters: 3.8e9
active-parameters:
layers: 32
width: 3072
ffn-width: 8192
head-dimension: 128
attention-heads: 24
key-value-heads: 8
vocabulary: 200064
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[LongRoPE]]"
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
training-tokens: 5.0e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A 5-trillion-token corpus of filtered public web documents, selected high-quality educational data, code and Phi-4 synthetic textbook-like data, with the mixture re-tuned toward reasoning data, as Section 3.1.1 and the model card of the released weights (`microsoft2025phi`) describe it."
# Post-training
post-training: ["[[Direct preference optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Phi-4-mini** is Microsoft's open-weight 3.8-billion-parameter dense decoder-only language model of February 2025, trained on a 5-trillion-token corpus of publicly available documents filtered for quality, selected high-quality educational data, code and newly created synthetic "textbook-like" data, and post-trained with supervised fine-tuning and [[Direct preference optimization]]. Its 32 blocks have a width of 3,072 and hold [[Grouped-query attention]] with 24 query heads of dimension 128 and 8 key and value heads, a feed-forward block of width 8,192 with the [[SwiGLU]] activation, [[RMSNorm]] normalization and [[Residual connection]]s, as the released modelling file of the configuration's Phi3ForCausalLM architecture does; the input and output embeddings are tied, and positions are encoded by [[LongRoPE]], which the released configuration extends from 4,096 to 131,072 positions and the report gives as the 128K context, over the o200k_base tiktoken vocabulary of 200,064 tokens. The model card of the released weights (`microsoft2025phi`) gives the release date, the licence, the 5T training tokens and the two post-training stages; the report's Phi-4-Multimodal adds vision and speech/audio input to this same backbone through Mixture-of-LoRAs, and this entry is the language model, released as `microsoft/Phi-4-mini-instruct`.

```quote
Phi-4-Mini and Phi-4-Multimodal share the same language model backbone. Phi-4-Mini consist of 32 Transformer layers with hidden state size of 3,072 and tied input / output embedding which reduces the memory consumption significantly while providing much wider coverage of vocabularies compared Phi-3.5. Each Transformer block includes an attention mechanism based on Group Query Attention (GQA) [ALTdJ+23], which optimizes key and value memory (KV cache) usage for long-context generation. Specifically, the model employs 24 query heads and 8 key/value heads, reducing KV cache consumption to one-third of its standard size. Additionally, in the RoPE configuration [SAL+24], a fractional RoPE dimension is used, ensuring that 25% of the attention head dimension remains position-agnostic. [...] All Phi-4-Mini models use the tokenizer $\text{o200k}\_\text{base}$ tiktoken [...] with a vocabulary size of 200,064 intended to support multilingual and multimodal input and output more efficiently. All models are based on decoder-only Transformer [VSP+17] and support 128K context length based on LongRoPE [DZZ+24a].
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`, and the report states the same where it states them: 32 layers, a width of 3,072, 24 query heads and 8 key and value heads (grouped-query attention, groups of three), tied input and output embeddings and a vocabulary of 200,064 tokens. The report rounds the context to 128K, which is the configuration's 131,072 tokens. The feed-forward width of 8,192, the head dimension of 128 (the width over the 24 query heads), the SiLU activation of the feed-forward blocks, RMSNorm normalization and no attention biases are not in the report; the report gives none of these except the vocabulary and the context length, and the configuration describes the released weights.
- The configuration does not say whether the RMSNorm layers stand before or after each block or whether the queries and keys are normalized before their product, so `norm-placement` and `qk-norm` are left empty. The report does not name the optimizer, the learning-rate schedule beyond its peak-learning-rate rule — a power law in the total number of training tokens with exponent -0.32 and a constant tuned for this model — the batch size or the training precision, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty; the configuration's `torch_dtype` bfloat16 is the format of the released weights, which `precision` does not record. The report gives the corpus as 5 trillion tokens (Section 3.1.1), and the model card of the released weights gives the same 5T tokens with the training hardware (512 A100-80G GPUs, 21 days, November to December 2024).
- The post-training property links [[Direct preference optimization]], the one method of the two the model card of the released weights names for the released checkpoint (supervised fine-tuning and direct preference optimization); the wiki has no entry for supervised fine-tuning, and it is named here and in the summary. The safety post-training of Section 5.1 follows the Phi-3 approach with preference datasets. `reasoning-mode` is left empty: the report's reasoning-enhanced Phi-4-Mini is a separate experimental model that the report says will not be released concurrently with Phi-4-Mini, and its Roll-Out DPO data was not applied to the officially released checkpoint (Abstract footnote, Section 3.1.3). `distilled-from` is left empty: the report names no teacher model of the released checkpoint, and the synthetic data it names is Phi-4's own.
- The model card calls the model dense, and the configuration names no expert fields, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty and every parameter acts on every token. The configuration's `sliding_window` of 262,144 exceeds the context and `full_attn_mod` is 1, so no layer runs a sliding window; `layer-pattern` is left empty, as every block holds the same attention.
- The entry is of the released checkpoint `microsoft/Phi-4-mini-instruct`, whose repository the Hugging Face record dates to 2025-02-19 and whose model card gives the release date of February 2025; the technical report is dated March 2025 and describes the model family, Phi-4-Mini and Phi-4-Multimodal, whose language backbone this entry states.