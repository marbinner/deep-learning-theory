---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 7-billion-parameter dense decoder-only language model of February 2024, released with open weights and trained on 6T tokens."
axis: architecture
source: "[[gemma2024gemma]]"
locator: "Section 2, Table 1; Section 3, Table 2; Section 4.1"
# Release
developer: Google DeepMind
released: "2024-02-21"
open-weights: yes
license: Gemma
modalities: text
config: https://huggingface.co/google/gemma-7b/raw/main/config.json
# Size
parameters: 8538074112
active-parameters:
layers: 28
width: 3072
ffn-width: 24576
head-dimension: 256
attention-heads: 16
key-value-heads: 16
vocabulary: 256000
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 6e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Primarily English web documents, mathematics and code"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 7B** is the 7-billion-parameter member of Google DeepMind's Gemma family of open-weight language models: a dense decoder-only Transformer pretrained on 6T tokens of primarily English web documents, mathematics and code, and trained on a context length of 8192 tokens. Its 28 blocks use [[Multi-head attention]] with 16 query heads and 16 key and value heads of dimension 256, and a feed-forward block that replaces the rectifier with an approximation of the [[GeGLU]] activation; each sub-layer is preceded by [[RMSNorm]], positions enter through [[RoPE|rotary position embeddings]] in every layer, and the input and output embeddings are shared. What is particular to it among the two Gemma sizes is the attention: the 7B model keeps multi-head attention, while the 2B checkpoints use multi-query attention with a single key and value head, which the report bases on ablations that showed that multi-query attention works well at small scales.

```quote
The Gemma model architecture is based on the transformer decoder (Vaswani et al., 2017). The core parameters of the architecture are summarized in Table 1. Models are trained on a context length of 8192 tokens. [...] Notably, the 7B model uses multi-head attention while the 2B checkpoints use multi-query attention (with $num\_kv\_heads=1$), based on ablations that showed that multi-query attention works well at small scales (Shazeer, 2019). [...] Rather than using absolute positional embeddings, we use rotary positional embeddings in each layer; we also share embeddings across our inputs and outputs to reduce model size. [...] The standard ReLU non-linearity is replaced by the approximated version of the GeGLU activation function. [...] We normalize the input of each transformer sub-layer, the attention layer and the feedforward layer, with RMSNorm (Zhang and Sennrich, 2019) to stabilize the training.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth of 28, the width of 3072, the 16 query heads, the 16 key and value heads, the head size of 256 and the context of 8192 tokens.
- Table 1 gives the feed-forward hidden dimension as 49152, twice the configuration's `intermediate_size` of 24576, which is the width of the gated hidden layer; the entry takes the configuration.
- Table 1 gives a vocabulary of 256,128 and Table 2 counts 786,825,216 embedding parameters, which is 256,128 rows of 3,072; the configuration file of the released weights gives `vocab_size` 256,000, and the entry takes the configuration.
- Table 2 gives 786,825,216 embedding and 7,751,248,896 non-embedding parameters, 8,538,074,112 in all; the paper calls the model a 7 billion parameter model and does not say which of the two counts the name uses.
- The repository `google/gemma-7b` is gated: the configuration file at the address in `config` is readable only by a reader who has accepted the licence. The numbers above were read from the same file in the ungated copy `unsloth/gemma-7b`, which agrees with Table 1 on the depth, the width, the query and key-value heads, the head size and the context, and differs on the feed-forward width and the vocabulary.
- Every layer has full multi-head attention, so `layer-pattern` is left empty. No source states a query-key normalization, and the entry leaves `qk-norm` empty.
- The entry is the pretrained checkpoint `google/gemma-7b`. The instruction-tuned checkpoint `google/gemma-7b-it` is trained from it by supervised fine-tuning on English synthetic and human-written prompt-response pairs, followed by reinforcement learning from human feedback (Sections 5.1 to 5.4), so `post-training` is empty for the base model.
- The report does not give the optimizer, the learning-rate schedule, the batch size or the numerical precision of pretraining, and those properties are left empty. It says only that the optimizer state is sharded with techniques similar to ZeRO-3 (Section 3).
- The report gives no release date and no licence. `released` is the date of [Google's announcement](https://blog.google/innovation-and-ai/technology/developers-tools/gemma-open-models/) of the family, and `license` is the `license` field of the [model card](https://huggingface.co/google/gemma-7b) of the released weights.
