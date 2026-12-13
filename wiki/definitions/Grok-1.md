---
type: definition
kind: object
family: trained-model
summary: "xAI's 314-billion-parameter mixture-of-experts language model of March 2024, released with open weights: 64 layers, 48 query heads sharing 8 key and value heads, and 8 experts of which 2 act on each token."
axis: architecture
source: "[[Grok-1 open release announcement]]"
locator: "Model details"
# Release
developer: xAI
released: "2024-03-17"
open-weights: yes
license: Apache 2.0
modalities: text
config:
# Size
parameters: 3.14e11
active-parameters: 8.6e10
layers: 64
width: 6144
ffn-width: 32768
head-dimension: 128
attention-heads: 48
key-value-heads: 8
vocabulary: 131072
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
experts: 8
active-experts: 2
shared-experts:
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision: bf16
multi-token-prediction:
data: "A large amount of text data, as far as the announcement says."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Grok-1** is xAI's 314-billion-parameter Mixture-of-Experts language model, a decoder-only Transformer released with its weights and architecture under the Apache 2.0 license in March 2024, as the base checkpoint of the pre-training that concluded in October 2023 and not fine-tuned for any specific application. It has 64 layers of width 6144, and its attention is [[Grouped-query attention]]: 48 query heads share 8 key and value heads, with [[RoPE]] rotary position embeddings. Each layer sends its tokens to a mixture of 8 feed-forward experts and keeps the 2 with the highest router probabilities, weighted by those probabilities, so 25% of the weights act on one token; the experts are gated blocks of [[GELU]] activation. Positions are encoded by rotary embeddings, each block adds its attention and feed-forward outputs to the residual stream under pre-normalization with [[RMSNorm]], and the input and output embeddings share one matrix over the 131,072 tokens of the SentencePiece tokenizer. The model was trained from scratch on a custom training stack on top of JAX and Rust; the announcement gives no training precision, and the code runs the released model in bfloat16.

```quote
We are releasing the base model weights and network architecture of Grok-1, our large language model. Grok-1 is a 314 billion parameter Mixture-of-Experts model trained from scratch by xAI. This is the raw base model checkpoint from the Grok-1 pre-training phase, which concluded in October 2023. This means that the model is not fine-tuned for any specific application, such as dialogue. [...] 314B parameter Mixture-of-Experts model with 25% of the weights active on a given token.
```

## Remarks

- The repository publishes no configuration file: the numbers of the architecture are read from the model specifications in the README of the code repository, from the configuration that the repository's own loader `run.py` sets for the released checkpoint, and from the code of the released model in `model.py`, which the README's specifications agree with. The released checkpoint holds the weights in an int8 quantization with scales; the code casts activations and the attention softmax to bfloat16 and float32 respectively.
- The expert width and the head dimension are read from the code of the released model, not stated by any source as the configuration the model was trained with: the loader `run.py` sets the widening factor to 8 and the key size to 128 for the released checkpoint, and the code computes the feed-forward width of an expert from the widening factor as two thirds of eight times the width, rounded up to a multiple of 8, which gives 32768 for the width of 6144, while the key size 128 over the 48 query heads gives the width 6144. So `ffn-width` is 32768 and `head-dimension` is 128, read from `run.py` and `model.py`; whether the training run used the loader's numbers exactly is not published.
- The input and output embeddings are tied: the code decodes the final embeddings with the transpose of the input embedding matrix ("here, we use tied weights"), and no source gives a separate output matrix.
- The routing is top-2 over 8 experts with the router probabilities as the weights of the chosen experts, which is the [[Top-k gating|top-k gating]] of the [[Sparsely-gated mixture of experts]] entry; the code adds no noise to the router and names no balancing loss, and whether the training run used one is not disclosed. No expert acts on every token, so `shared-experts` is 0 by the source's own description and is left out rather than written.
- Every block applies [[RMSNorm]] before its attention and before its feed-forward sub-block and adds the output of each to the residual stream; the code also normalizes the attention output once more before adding it, and the final embeddings are normalized before the output layer.
- The attention logits are computed in float32, multiplied by a soft clamp at 30 before the softmax, and the router probabilities are computed in float32; neither the clamp nor the router is a property of the catalogue.
- The `precision` property is bfloat16 because the code casts the model's activations and the key-value cache to that format; the announcement gives no training precision, and the repository is inference code, so the figure is the released model's forward-computation dtype, not a statement about the training run. The 8-bit quantization is of the released weights, not of the training run.
- The release date is that of the announcement, 17 March 2024; the checkpoint files were uploaded to Hugging Face on 17 March 2024, and the repository's commit history shows no upload on any later day.
- No figure of the wiki shows this page's subject, so the entry shows none.
