---
type: definition
kind: object
family: trained-model
summary: "The Technology Innovation Institute's 40-billion-parameter causal decoder-only language model of May 2023, pretrained on 1,000 billion tokens of RefinedWeb and curated text and released with open weights."
axis: architecture
source: "[[almazrouei2023falcon]]"
locator: "Table 1; Table 16; Sections 4.3, 5.1 and 5.2"
# Release
developer: Technology Innovation Institute
released: "2023-05"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/tiiuae/falcon-40b/raw/main/config.json
# Size
parameters: 4.1303293952e10
active-parameters:
layers: 60
width: 8192
ffn-width: 32768
head-dimension: 64
attention-heads: 128
key-value-heads: 8
vocabulary: 65024
context-length: 2048
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: attention in every block
positional-encoding: "[[RoPE]]"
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
training-tokens: 1.0e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "1,152 (global batch size; the report gives the number without its unit)"
precision: bf16
multi-token-prediction: no
data: "Predominantly RefinedWeb, a filtered and deduplicated web crawl: 76% English and 8% European RefinedWeb, 6% books, 5% conversations, 3% code and 2% technical text from arXiv, PubMed, USPTO and Wikipedia, with no source upsampled."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Falcon 40B** is the 40-billion-parameter causal decoder-only language model that the Technology Innovation Institute released in May 2023 as the middle member of its Falcon series, pretrained on 1,000 billion tokens of a corpus that is predominantly web text. Its architecture is based on PaLM with the changes that the report chose for inference and training throughput rather than for downstream quality: attention is multigroup, an extension of multiquery attention in which the 128 query heads share 8 key and value heads, one per tensor-parallel degree of the training run, and its queries and keys carry [[RoPE|rotary position embeddings]]; the feed-forward block is a plain two-layer network of width 32,768 with [[GELU]] rather than a gated linear unit, because the report judged the extra memory of the gated variant not worth its gain; attention and feed-forward blocks are computed in parallel, each from its own [[Layer normalization (definition)|layer normalization]] of the block's input, and their outputs are summed into a [[Residual connection]]; and the linear layers carry no biases. It was pretrained with [[AdamW]] at a learning rate of 1.85e-4, warmed up over 4 billion tokens and decayed by [[Cosine decay|cosine]] to a tenth of that value, at a batch size of 1,152 that was itself ramped up over 100 billion tokens, in bfloat16, with z-loss and a weight decay of 0.1; the input and output embeddings are tied.

```quote
We introduce the Falcon series: 7B, 40B, and 180B parameters causal decoder-only models trained on a diverse high-quality corpora predominantly assembled from web data. [...] Architecture. We use multigroup attention (Section 4.3.1) to improve the scalability of inference, an extension of multiquery (Shazeer,, 2019); we use rotary embeddings (Su et al.,, 2021); we do not use GLU (Shazeer,, 2020) because of the increased memory footprint, and use vanilla GeLU instead; we use parallel attention and MLP blocks (Wang and Komatsuzaki,, 2021) and remove biases from linear layers (Chowdhery et al.,, 2022).
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which agrees with Table 16 of the report on the depth of 60, the width of 8,192, the 128 query heads, the 8 key and value heads, the vocabulary of 65,024 and the sequence length of 2,048, and with the model card on the head dimension of 64. The configuration has no key for the feed-forward width; the model code published with the weights fixes it at four times the hidden size, 32,768, and the parameter count of the released tensors agrees with that width.
- The report says the architecture of the models is based on PaLM (Section 1), and the [model card](https://huggingface.co/tiiuae/falcon-40b) says it is broadly adapted from the GPT-3 paper with the differences it lists. The model card describes the attention as multiquery with an internal variant that uses independent keys and values per tensor-parallel degree, which is what the report calls multigroup and what the entry links as grouped-query attention.
- The report's Table 1 and Table 16 give 1,000 billion tokens for Falcon-40B, and the model card states the same.
- The report says that the series keeps its input and output embeddings tied (Section 5.2.1), and the model class published with the weights declares the output head tied to the input embedding. The released repository stores both `transformer.word_embeddings.weight` and `lm_head.weight`, 41,835,970,560 tensors in all, of which 532,676,608 are the second copy of the input embedding; the entry records 41,303,293,952 parameters, the stored tensors less that copy, and the report and the model card call the model 40B.
- The report and the model card disagree on the fractions of the data mixture. Table 15 of the report gives 76% RefinedWeb-English, 8% RefinedWeb-Europe, 6% books, 5% conversations, 3% code and 2% technical text, and says that the same mixture in percentage is used for Falcon-7B, 40B and 180B; the model card's table for Falcon-40B gives 75%, 7%, 6%, 5%, 5% and 2% of the 1,000 billion tokens, that is 750B, 70B, 60B, 50B, 50B and 20B. The entry records the report's percentages, which are the source it cites.
- The training hyperparameters are those of Table 16 of the report and of the model card, which agree: a learning rate of 1.85e-4, a warm-up over 4 billion tokens, a cosine decay dividing the rate by 10, a batch size of 1,152 with a ramp-up over 100 billion tokens, a weight decay of 0.1 and z-loss of 1e-4. The report gives the batch size as a number without a unit, and the entry does not supply one.
- The model is dense: the report describes no mixture of experts and the configuration file names no expert parameters, so `active-parameters`, `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` stay empty rather than repeat the total or record a zero that no source states.
- The report's model card states a causal language modeling objective (Appendix C), which is next-token prediction, and the entry records `multi-token-prediction: no`. The report says nothing of a normalization of queries and keys before their product, and the model card calls the released base model a raw pretrained model with no post-training; those properties stay empty. The instruction-tuned and chat variants are separate releases and not the subject of this entry.
- The weights were released under the Apache 2.0 license (Section 8 and the model card); the Hugging Face repository was created on 24 May 2023, which is the month the entry records.
