---
type: definition
kind: object
family: trained-model
summary: "BigScience's 176-billion-parameter BLOOM fine-tuned on xP3, the multitask prompted finetuning of the BLOOMZ and mT0 models, on Hugging Face as bigscience/bloomz."
axis: architecture
source: "[[muennighoff2022crosslingual]]"
locator: "Abstract; Sections 3.1 and 3.2; Appendix C, Table 3; Appendix G, Table 6; the model card for the licence and the finetuning steps, tokens and precision of the released checkpoint; the BLOOM report for the architecture, the pre-training and the finetuning hyperparameters"
# Release
developer: "BigScience"
released: "2022-09"
open-weights: yes
license: "bigscience-bloom-rail-1.0"
modalities: text
config: https://huggingface.co/bigscience/bloomz/raw/main/config.json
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
data: "Pretrained on the ROOTS corpus, the multilingual corpus of 498 Hugging Face datasets, 1.61 terabytes of text in 46 natural languages and 13 programming languages that BLOOM was trained on; fine-tuned on xP3, the multitask prompted finetuning corpus of multilingual datasets with English prompts, which extends the P3 task taxonomy with 30 new multilingual datasets and holds the same 46 natural languages and code as ROOTS"
# Post-training
post-training:
reasoning-mode:
distilled-from:
built-from: "[[BLOOM]]"
review: draft
---

**BLOOMZ** is BigScience's 176-billion-parameter open-weight language model obtained by multitask prompted finetuning (MTF) of the pretrained multilingual [[BLOOM]] model on xP3, the crosslingual task mixture the paper introduces by extending the P3 task taxonomy with 30 new multilingual datasets to the same 46 natural languages and code as the ROOTS corpus; the entry describes the main checkpoint, released on Hugging Face as `bigscience/bloomz`. The finetuning computes the loss only on the target tokens of each prompted example, downscaling each token's loss by the length of its target so that short and long targets carry the same weight, skips samples longer than 2048 tokens, packs several samples into one training sequence, and selects the final checkpoint on validation performance; the budget was 13 billion tokens and the released checkpoint was finetuned for 498 steps over 2.09 billion tokens in bfloat16, early-stopped on validation performance (Table 6 of the paper). The architecture is BLOOM's, which the model card says is the same as BLOOM's: the released configuration file gives the 70 layers of width 14,336 and the 112 [[Multi-head attention]] heads, and the BLOOM report gives the [[GELU]] feed-forward activations, the [[ALiBi]] positional encodings, the tied input and output embeddings and the 250,680-token byte-level BPE vocabulary; the configuration's `apply_residual_connection_post_layernorm: false` places the [[Layer normalization (definition)|layer normalization]] before each sub-block, and the blocks are joined by [[Residual connection|residual connections]]; the pretraining properties describe BLOOM, trained on the [[ROOTS corpus]] for 366 billion tokens with [[Adam]] and a [[Cosine decay|cosine decay]] in bfloat16.

```quote
We apply MTF to the pretrained multilingual BLOOM and mT5 model families to produce finetuned variants called BLOOMZ and mT0. [...] BLOOMZ / mT0: Models finetuned on xP3, which consists of multilingual datasets with English prompts. [...] We finetune the models for an additional 13 billion tokens with loss only being computed on target tokens. [...] As targets vary in length from just one to hundreds of tokens, we downscale the loss of each token by the length of the target it belongs to. This ensures short targets (e.g. for multiple-choice QA) get the same weight as long targets (e.g. for translation). We skip samples longer than 2048 tokens and use packing to train efficiently on multiple samples at a time Kosec et al. (2021). We select the final checkpoint based on validation performance.
```

## Remarks

- The entry is the main BLOOMZ checkpoint, the repository `bigscience/bloomz` that Table 3 of the paper names as the "176B parameter model finetuned on xP3", not the variants BLOOMZ-P3 (finetuned on the English-only P3), BLOOMZ-MT (finetuned on xP3mt, with machine-translated prompts), the smaller sizes from 560M to 7.1B, or the pretrained BLOOM itself. The `built-from` property names [[BLOOM]], the model whose weights the finetuning starts from; the paper does not call BLOOMZ a variant of any entry of the family, so `variant-of` is left empty, as the Aya 23 entry does.
- The architecture numbers are read from the configuration file of the released weights, whose keys are `n_layer` 70, `n_embed` 14336, `num_attention_heads` 112, `seq_length` 2048 and `vocab_size` 250880; the model card says the architecture is the same as BLOOM's and refers to the configuration file. The `vocabulary` property is the tokenizer's 250,680, the number the released `tokenizer.json` has and that the BLOOM entry records; the configuration's `vocab_size` 250,880 is the size of the embedding matrix, 250,680 tokenizer items plus the 200 tokens reserved for future applications, as the BLOOM entry explains. The configuration has no key for the feed-forward width, the head dimension, the key-value heads or the query-key normalization, so those are left empty as the BLOOM entry leaves them; the token mixer, the positional encoding and the activation are BLOOM's, which the paper's "an architecture similar to GPT-3" does not name and the BLOOM report does (Table 3: "Position emb. Alibi", "Activation GELU"); the layer normalization before each sub-block and the residual connections are read from the released configuration file, whose `apply_residual_connection_post_layernorm: false` places the normalization before each sub-block, and the report does not describe them.
- The `parameters` property is the exact count of the BLOOM model card, 176,247,271,424, for the identical architecture: the BLOOMZ paper and model card give only "176 billion parameters" and "176B", and the finetuning changes no weight's shape, as the released configuration file and the parameter count of the repository show. The `tied-embeddings` property is yes, as for BLOOM, whose architecture the card says BLOOMZ shares; the configuration has no `tie_word_embeddings` key.
- The `pretraining` properties describe the pre-training of the model this entry is fine-tuned from, as the `data` property of the T0 and Flan-T5 entries does for their initialization: BLOOM was pretrained on the ROOTS corpus for 366 billion tokens with [[Adam]], a cosine decay schedule and a global batch size of 2,048 in bfloat16 ([[bigscience2022bloom]], Section 3.5 and Table 3). The paper says BLOOM models were pretrained for "around 350 billion tokens" (Section 3.2), the figure the BLOOM report refines to 366 billion in all; the entry takes the report's. The `data` property names both stages: the ROOTS pretraining of BLOOM and the xP3 finetuning that defines BLOOMZ.
- The `post-training` property is left empty: the multitask prompted finetuning that defines BLOOMZ is supervised fine-tuning, and the wiki has no entry for supervised fine-tuning that the property can take, as the T0, Flan-T5 and Alpaca 7B entries record for the same reason; `reasoning-mode` and `distilled-from` are left empty too, no source describing either.
- The `released` date is the month the weights were first uploaded: the Hugging Face repository `bigscience/bloomz` was created on 17 September 2022, and the commit of that day, "Upload files", adds the weights, the configuration and the tokenizer together; the README was added on 11 October 2022, and the arXiv v1 followed on 3 November 2022; the model card gives no date of its own. The licence is the `bigscience-bloom-rail-1.0` of the card's front matter, the RAIL licence Table 3 of the paper names for the BLOOM(Z) models. The finetuning numbers the card states — 498 steps, 2.09 billion tokens, bfloat16 — are the finetuning of the released checkpoint, not a pre-training, so they are in the body and not in the `pretraining` properties; Table 6 of the paper gives the same 2.09 billion tokens for BLOOMZ, early-stopped on validation performance. The paper and the card give no finetuning optimizer, learning rate, batch size or schedule; Table 3 of the BLOOM report does, for the same models: constant 2.0e-5, global batch 2048 sequences and a budget of 13 billion tokens with early stopping, which the entry does not adopt because the report is a source of the pre-training rather than of this checkpoint.