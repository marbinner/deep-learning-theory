---
type: definition
kind: object
family: trained-model
summary: "Google's instruction-tuned T5 of October 2022, on Hugging Face as google/flan-t5-xxl: the 11-billion-parameter XXL of five checkpoints fine-tuned on 1,836 instruction tasks, beating T5-XXL by 26.6 points on the paper's normalized average."
axis: architecture
source: "[[chung2022scaling]]"
locator: "Sections 2, 5 and 7; Appendices E and G"
# Release
developer: Google
released: "2022-10"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/google/flan-t5-xxl/raw/main/config.json
# Size
parameters: 11000000000
active-parameters:
layers: 48
width: 4096
ffn-width: 10240
head-dimension: 64
attention-heads: 64
key-value-heads:
vocabulary: 32128
context-length:
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[T5 relative position bias]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Pretrained T5 checkpoints; the released weights are initialized from the T5 1.1 LM-adapted checkpoints — T5 1.1, which the report describes as T5 further trained on 100B additional tokens from C4 under a language-modeling objective — and fine-tuned on a mixture of 1,836 instruction tasks from the Muffin, T0-SF, NIV2 and chain-of-thought mixtures"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Flan-T5** is the family of dense encoder-decoder text-to-text transformers that Google instruction-finetuned on a collection of 1,836 datasets phrased as instructions — the "Flan" finetuning procedure of [[chung2022scaling]] — and released as public checkpoints at five sizes, from 80M (Small) to 11B (XXL) parameters, in October 2022 under the Apache 2.0 licence; the entry describes the largest, Flan-T5-XXL, whose weights are on Hugging Face as `google/flan-t5-xxl`. Each checkpoint is initialized from a pretrained T5 of the same size and finetuned with the [[Adafactor]] optimizer under a constant learning-rate schedule, on training examples packed into single sequences, with the finetuning costing 0.2% of the pre-training compute of the 11B model. The XXL keeps the architecture of T5: a 24-layer encoder and a 24-layer decoder, each a stack of blocks of [[Multi-head attention]] with 64 heads and a [[T5 relative position bias]] on the attention logits, feed-forward blocks of [[GeGLU]] of width 10,240, [[Layer normalization (definition)|layer normalization]] placed before each sub-block, and [[Residual connection|residual connections]]; the width is 4,096, the input and output embeddings are not tied, and the vocabulary holds 32,128 tokens. The finetuning gives it strong zero-shot, few-shot and chain-of-thought abilities: on the paper's held-out benchmarks its normalized average is 23.7, against −2.9 for the T5-XXL it was initialized from, and it outperforms PaLM 62B on some challenging BIG-Bench tasks.

```quote
We also publicly release Flan-T5 checkpoints, [...] which achieve strong few-shot performance even compared to much larger models, such as PaLM 62B. [...] We call this finetuning procedure Flan (Wei et al., 2021, Finetuning language models;) and prepend ‘‘Flan’’ to the resulting finetuned models (e.g., Flan-PaLM). [...] These models are based on pretrained T5 (Raffel et al., 2020) and fine-tuned with instructions for better zero-shot and few-shot performance. There is one fine-tuned Flan model per T5 model size.
```

## Remarks

- The entry is the XXL checkpoint, the one the plan's line names. The architecture numbers are read from the published `config.json` of the released weights, whose keys are `d_model` 4096, `d_ff` 10240, `num_layers` 24, `num_decoder_layers` 24, `num_heads` 64, `d_kv` 64, `vocab_size` 32128, `tie_word_embeddings` false and `feed_forward_proj` `gated-gelu`; where the report and the configuration differ, the configuration describes the released weights. The `layers` property counts every block of the encoder-decoder, 24 in each, so 48 in all, as the encoder-decoder entries of this family do.
- The head dimension follows the convention of the T5 entry: the configuration gives `d_kv` 64, the inner dimension of each key and value, and `num_heads` 64, so a query head is $4096/64 = 64$ wide as well; `key-value-heads` is left empty, the source naming no separate count of key and value heads beyond the 64 heads.
- The report gives the parameter count only as "11 billion weights" for Flan-T5-XXL (Appendix G, Table 26) and as 11B in Table 2; the entry writes it as 1.1e10. The Hugging Face model card says 11B parameters.
- The positional encoding is the T5 relative position bias, the scheme of [[raffel2020exploring]] that the [[T5 relative position bias]] entry defines: the configuration keeps `relative_attention_num_buckets` 32 and `relative_attention_max_distance` 128, the two numbers of that scheme, and the T5 1.1 checkpoints it inherits from use it. The token mixer, the normalization and the connections are those of T5, which the report says the models are based on. The released weights were committed in float32 (`torch_dtype` in the configuration), but the configuration does not name a training precision, so `precision` is left empty.
- The report does not state a context length, a number of pre-training tokens, a pre-training optimizer or schedule, a batch size or a training precision for the released checkpoints, and the configuration gives none of them; those properties are left empty. The `data` property names what the report and the T5X documentation state: the checkpoints are initialized from the T5 1.1 LM-adapted checkpoints — T5 1.1, which the report describes as T5 trained on 100B additional tokens from C4 under a standard language-modeling objective — and fine-tuned on the instruction mixture of Section 2.1.
- The `post-training` property is left empty: the finetuning that defines the model is the Flan instruction finetuning of Section 2.2, and the wiki has no entry for supervised fine-tuning that the property can take, as the T5 entry records for the same reason. The instruction-finetuned checkpoints are the released weights this entry describes, so `reasoning-mode` and `distilled-from` are left empty too.
- The `released` date is the month the paper first appeared and the checkpoints were announced: the arXiv v1 of 20 October 2022, with the Hugging Face repository `google/flan-t5-xxl` created on 21 October 2022. The licence is the Apache 2.0 the model card states.
