---
type: definition
kind: object
family: trained-model
summary: "DeepMind's 280-billion-parameter autoregressive Transformer language model of 2021, trained on 300 billion tokens of MassiveText, with weights not released."
axis: architecture
source: "[[rae2021scaling]]"
locator: "Section 3.1, Table 1; Section 3.2"
# Release
developer: DeepMind
released:
open-weights: false
license:
modalities: text
config:
# Size
parameters: 2.8e11
active-parameters:
layers: 80
width: 16384
ffn-width: 65536
head-dimension: 128
attention-heads: 128
key-value-heads: 128
vocabulary: 32000
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Relative position representations]]"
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
training-tokens: 3e11
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "3M to 6M tokens"
precision: bf16
multi-token-prediction: false
data: "MassiveText: 2.35 billion documents, about 10.5 TB of English text from web pages, books, news articles and code, sampled non-uniformly during training (MassiveWeb 48%, Books 27%, C4 10%, News 10%, GitHub 3%, Wikipedia 2%)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gopher** is DeepMind's 280-billion-parameter autoregressive Transformer language model, the largest of six models from 44 million to 280 billion parameters that the report trains on the same corpus for the same number of tokens ([[rae2021scaling]], Sections 3.1 and 4.3). It has 80 blocks of [[Multi-head attention]] with 128 heads of dimension 128, a residual-stream width of 16,384 and a feed-forward width of 65,536, a SentencePiece vocabulary of 32,000 tokens and a 2,048-token context. It follows the report's base architecture, the autoregressive Transformer, with two changes: [[RMSNorm]] in place of layer normalization, and a relative positional encoding in place of absolute positions, which lets the model be evaluated on sequences longer than those it was trained on. It was trained for 300 billion tokens of MassiveText with [[Adam]], a warmup from $10^{-7}$ to a maximum learning rate of $4\times10^{-5}$ over 1,500 steps followed by a [[Cosine decay|cosine decay]] by a factor of ten, in bfloat16, with a batch size raised from three to six million tokens (Sections 3.1, 3.2 and 3.4). The weights were never released: the model card says that the model will not be made available publicly (Appendix B).

```quote
In this paper we present results on six Transformer language models ranging from 44 million to 280 billion parameters, with the architectural details displayed in Table 1. We refer to the largest as Gopher and the entire set of models as the Gopher family. We use the autoregressive Transformer architecture detailed in Radford et al. (2019) with two modifications: we use RMSNorm (Zhang and Sennrich, 2019) instead of LayerNorm (Ba et al., 2016), and we use the relative positional encoding scheme from Dai et al. (2019) rather than absolute positional encodings. Relative encodings permit us to evaluate on longer sequences than we trained on, which improves the modelling of articles and books as shown in Section D.6. We tokenize the text using SentencePiece (Kudo and Richardson, 2018) with a vocabulary of 32,000 and use a byte-level backoff to support open-vocabulary modelling.
```

## Remarks

- The report gives 280 billion parameters and no exact count, and there is no published configuration file: the weights were not released, so `config` is left empty and `parameters` carries the report's number.
- Table 1's "Key/Value Size" column is the head dimension: it equals the model width divided by the number of heads in every row, and gives 128 for Gopher. The feed-forward width is four times the model width (Table 1 caption), so 65,536.
- The report gives one head count, so every query head has its own key and value head; the model uses multi-head attention and not grouped-query or multi-query attention.
- The report names only two modifications to its base architecture, and does not list the activation function, where the normalization stands relative to each block, or whether queries and keys are normalized, so `activation`, `norm-placement` and `qk-norm` are left empty. `connection` is the residual connection of that base architecture, which the report does not describe separately.
- Every block has a dense feed-forward network, so every parameter acts on every token and `active-parameters` is left to equal `parameters`. The report uses no mixture of experts, so `experts` and the other routing properties are left empty.
- The report discloses the positional encoding: it adopts a relative scheme in place of absolute positional encodings (Section 3.1). `positional-encoding` names [[Relative position representations]], the planned entry of the family for relative positions.
- The 2,048-token window is the context the model was trained with. The relative encodings let the report evaluate it on longer sequences (Section 3.1).
- The model card dates the model December 2020 and says that DeepMind will not make it available publicly (Appendix B), so `released` and `license` are left empty.
- Gopher is evaluated as pretrained, by prompting, without fine-tuning (Sections 4 and 6). The report also fine-tunes a copy on about 5 billion tokens of dialogue data, called Dialogue-Tuned Gopher, which is a separate model (Section 6.2).
- The model was trained in bfloat16, and the report later found that many parameters did not register updates; a float32 copy of the parameters in the optimizer state mitigated the loss (Appendix C).
