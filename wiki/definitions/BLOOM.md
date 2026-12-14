---
type: definition
kind: object
family: trained-model
summary: "BigScience's 176-billion-parameter open-access decoder-only Transformer language model, pretrained on the multilingual ROOTS corpus."
axis: architecture
source: "[[bigscience2022bloom]]"
locator: "Abstract; Sections 3.2, 3.3 and 3.5"
# Release
developer: "BigScience"
released: "2022-07"
open-weights: yes
license: "RAIL License v1.0"
modalities: text
config: https://huggingface.co/bigscience/bloom/raw/main/config.json
# Size
parameters: 176247271424
active-parameters:
layers: 70
width: 14336
ffn-width:
head-dimension:
attention-heads: 112
key-value-heads:
vocabulary: 250680
context-length: 2048
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[ALiBi]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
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
training-tokens: 366000000000
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "2048 (global batch size; the report does not give its unit)"
precision: bf16
multi-token-prediction: no
data: "The ROOTS corpus: 498 Hugging Face datasets, 1.61 terabytes of text in 46 natural languages and 13 programming languages."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**BLOOM** is BigScience's 176-billion-parameter open-access language model, a causal decoder-only Transformer trained on the [[ROOTS corpus]] of 46 natural languages and 13 programming languages. Two choices set it apart from the standard Transformer: [[ALiBi]], which the report describes as replacing positional information added at the embedding layer by attenuating the attention scores based on how far away the keys and queries are, and an additional [[Layer normalization (definition)|layer normalization]] immediately after the embedding layer was kept for training stability though it penalizes zero-shot generalization. Its blocks use [[Multi-head attention]] and [[GELU]] activations with 70 layers of width 14,336 and 112 heads, a byte-level BPE vocabulary and tied input and output embeddings; it was pretrained for 366 billion tokens with [[Adam]], a warmup of 375 million tokens followed by a [[Cosine decay|cosine decay]], in bfloat16 mixed precision.

```quote
As a step towards democratizing this powerful technology, we present BLOOM, a 176B-parameter open-access language model designed and built thanks to a collaboration of hundreds of researchers. BLOOM is a decoder-only Transformer language model that was trained on the ROOTS corpus, a dataset comprising hundreds of sources in 46 natural and 13 programming languages (59 in total).
```

## Remarks

- The `vocabulary` property is the tokenizer's 250,680, the number that Section 3.3 of the report and the model card give and that the released `tokenizer.json` has. The configuration file of the released weights gives `vocab_size` 250,880, which is the size of the embedding matrix: 250,680 tokenizer items plus the 200 tokens reserved for future applications (Section 3.3).
- The report describes an additional layer normalization immediately after the embedding layer, kept for training stability though it penalizes zero-shot generalization (Section 3.2), and gives the architecture of the model in Figure 5; it does not say where the layer normalization of each block stands relative to that block's attention and feed-forward sub-blocks, nor does it mention the configuration file of the released weights.
- The report also describes BLOOMZ, the same architecture finetuned on the xP3 collection of prompted datasets for multilingual zero-shot task generalization (Section 3.5). BLOOM itself is the pretrained model, and BLOOMZ is released as a separate model ([[BLOOMZ]]).
- The report gives the architecture of the 176-billion-parameter model in Section 3.2 and its training hyperparameters in Table 3. The [model card](https://huggingface.co/bigscience/bloom) on Hugging Face gives the exact parameter count and the release and licence.
