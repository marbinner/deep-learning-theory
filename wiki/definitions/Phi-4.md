---
type: definition
kind: object
family: trained-model
summary: "Microsoft's 14-billion-parameter open-weight decoder-only language model of December 2024, pretrained on about 10T tokens whose bulk is synthetic and post-trained with SFT and two rounds of DPO."
axis: architecture
source: "[[abdin2024phi4]]"
locator: "Section 3, Table 5"
# Release
developer: Microsoft
released: "2024-12"
open-weights: yes
license: MIT
modalities: [text]
config: https://huggingface.co/microsoft/phi-4/raw/main/config.json
# Size
parameters: 1.4e10
active-parameters:
layers: 40
width: 5120
ffn-width: 17920
head-dimension: 128
attention-heads: 40
key-value-heads: 10
vocabulary: 100352
context-length: 16384
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation:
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
training-tokens: 1.0e13
optimizer:
schedule:
batch-size: "5760 (global batch size; the report gives no unit)"
precision:
multi-token-prediction:
data: "Filtered web text and web rewrites (30% of training tokens), synthetic data (40%), code (20%) and targeted acquisitions such as academic data and books (10%); the model card puts multilingual data at about 8% of the whole (Section 3.2, Table 5, and the model card)."
# Post-training
post-training: ["[[Direct preference optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Phi-4** is Microsoft's 14-billion-parameter dense decoder-only language model, pretrained for approximately 10T tokens whose bulk is synthetic data and post-trained with one round of supervised fine-tuning and two rounds of [[Direct preference optimization]], the pairs of the first round coming from Pivotal Token Search. Its architecture closely follows phi-3-medium, with two changes the report names: the tiktoken tokenizer, at a padded vocabulary of 100,352 tokens, and full attention over the 4K context instead of phi-3-medium's 2K sliding window, later extended to 16K in midtraining with the rotary base frequency raised to 250K. Its 40 blocks each hold [[Grouped-query attention]] with 40 query heads and 10 key and value heads and a feed-forward block of width 17920 with the [[SiLU]] activation, under [[RMSNorm]] normalization placed before each sub-layer, as the released implementation of the configuration's Phi3ForCausalLM architecture does, with [[RoPE]] positional embeddings and [[Residual connection]]s, and with untied input and output embeddings.

```quote
The phi-4 model is based on a decoder-only transformer architecture [30] with $14$B parameters and a default context length of $4096$. This is later extended to a 16K context length during midtraining. The architecture closely follows phi-3-medium, except that we now use the tiktoken tokenizer (for better multilingual support) with a padded vocabulary size of 100,352 (including unused tokens) and we use full attention over the $4$K context length, rather than a $2$K sliding window used in phi-3-medium.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights on Hugging Face: 40 layers, a width of 5120, a feed-forward width of 17920, 40 query heads and 10 key and value heads (grouped-query attention, groups of four), a vocabulary of 100,352 tokens, a maximum context of 16,384 tokens, a rotary base of 250,000 as the report states, untied input and output embeddings, the SiLU activation of the feed-forward blocks, RMSNorm layers and no attention biases. The report gives none of these except the vocabulary and the context length, and says only that the architecture closely follows phi-3-medium; the configuration describes the released weights.
- The configuration does not say whether the RMSNorm layers stand before or after each block or whether the queries and keys are normalized before their product, so those two properties are left empty. The report does not name the optimizer and states no number format for training, so `optimizer` and `precision` are left empty; the configuration's `torch_dtype` bfloat16 is the format of the released weights, which `precision` does not record. The batch size is the report's "global batch size of 5760", which it gives without a unit, and the property records it so.
- The parameter count is the report's "14B"; the released safetensors files hold 14,659,507,200 parameters, which the Hugging Face page rounds to 15B and the model card also gives as 14B. The model card of the checkpoint gives the license (MIT), the release date (December 12, 2024), the training hardware (1920 H100-80G GPUs for 21 days) and the training data total (9.8T tokens); the report itself says "approximately 10T tokens" and does not name the hardware.
- The schedule property is left empty: the report says "linear warm-up and decay schedules" but does not say whether the decay is to zero or over which part of training, and neither [[Linear warmup]] nor [[Linear decay]] alone names what it ran.
- The report gives no head dimension; the entry computes it as the configuration's width of 5120 over its 40 query heads, 128.
- The post-training property links [[Direct preference optimization]], the one method of the two rounds of DPO that has an entry of the catalogue; the supervised fine-tuning round and the Pivotal Token Search method that builds the first round's pairs have no entry, and are named here and in the summary. The second DPO round, judge-guided, is labelled by GPT-4o on responses of GPT-4o, GPT-4t and the model itself. `distilled-from` is left empty: Sections 1 and 6 call GPT-4o phi-4's teacher model, which phi-4 outscores on GPQA and MATH, and the abstract names GPT-4 as the teacher of the earlier Phi models and says phi-4 surpasses its teacher and that its data-generation and post-training techniques go beyond distillation; GPT-4o generates the responses of the judge-guided DPO pairs (Section 4.2 and Appendix A.2) and the answers, refusals and bogus questions of the hallucination data (Appendix A.1), and the report names no generator of the pretraining synthetic data.
- The report says nothing of whether the model is dense; the configuration names no expert fields and the entry leaves `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` empty, so every parameter acts on every token.
- The context length is the 16K the model was made for after midtraining; its default at the end of pretraining was 4096, as the report states.
