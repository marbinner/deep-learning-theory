---
type: definition
kind: object
family: trained-model
summary: "EleutherAI's open-weight 6.05-billion-parameter autoregressive Transformer language model of 2021, trained on the Pile and released on Hugging Face as EleutherAI/gpt-j-6b."
axis: architecture
source: "[[eleuthergptjcard]]"
locator: "Model Description; Training procedure"
# Release
developer: EleutherAI
released: "2021-06"
open-weights: yes
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/EleutherAI/gpt-j-6b/raw/main/config.json
# Size
parameters: 6053381344
active-parameters:
layers: 28
width: 4096
ffn-width: 16384
head-dimension: 256
attention-heads: 16
key-value-heads:
vocabulary: 50257
context-length: 2048
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "attention and feed-forward in parallel in each block"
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
norm-placement:
connection:
# Pretraining
training-tokens: 402000000000
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "512 sequences of 2,048 tokens (1,048,576 tokens per step)"
precision:
multi-token-prediction: no
data: "The Pile: 825.18 GiB of English text in 22 components, created by EleutherAI."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-J-6B** is EleutherAI's open-weight autoregressive Transformer language model of 2021, trained with Ben Wang's Mesh Transformer JAX on [[The Pile]]. Its 28 blocks have a width of 4,096 and a feed-forward width of 16,384; each splits the width into 16 attention heads of dimension 256, applies [[RoPE|rotary position embeddings]] to 64 dimensions of each head, and places its attention and feed-forward sub-blocks in parallel. The released model has a tokenizer vocabulary of 50,257 tokens in an embedding matrix of 50,400 rows, and its configuration gives [[GELU]] activations, [[Layer normalization (definition)|layer normalization]], untied input and output embeddings, and a context of 2,048 tokens. For a text $u_1, \dots, u_N$ of $N$ tokens the model assigns

$$P(u_1, \dots, u_N) = \prod_{i \le N} P(u_i \mid u_1, \dots, u_{i-1}),$$

where the product runs over the $N$ positions, and it was trained to maximize this probability with a cross-entropy loss, with [[AdamW]] and a linear warmup followed by a [[Cosine decay|cosine decay]], for 402 billion tokens over 383,500 steps on a TPU v3-256 pod. It is a pretrained model: the model card states that it has not been fine-tuned for downstream contexts.

> [!notation]
> - $P$ — the probability that the model assigns to a sequence of tokens.
> - $N$ — the number of tokens in a sequence.
> - $u$ — a token of a sequence, at position $i$ written $u_i$.

```quote
GPT-J 6B is a transformer model trained using Ben Wang's Mesh Transformer JAX. "GPT-J" refers to the class of model, while "6B" represents the number of trainable parameters. [...] The model consists of 28 layers with a model dimension of 4096, and a feedforward dimension of 16384. The model dimension is split into 16 heads, each with a dimension of 256. Rotary Position Embedding (RoPE) is applied to 64 dimensions of each head.
```

## Remarks

- The numbers of the architecture are those of the model card of the released weights and of its configuration file, [EleutherAI/gpt-j-6b](https://huggingface.co/EleutherAI/gpt-j-6b). The configuration gives `n_layer` 28, `n_embd` 4096, `n_head` 16, `n_positions` 2048, `vocab_size` 50400, `rotary` true with `rotary_dim` 64, `activation_function` `gelu_new`, `tie_word_embeddings` false and `n_inner` null, which is the default feed-forward width of four times the model dimension, 16384; the model card states the feed-forward width as 16384.
- The model card gives the tokenizer vocabulary as 50,257 and the embedding matrix as 50,400, of which only 50,257 entries are used by the GPT-2 tokenizer. `vocabulary` records the tokenizer's 50,257, as the schema defines it, and the configuration's `vocab_size` is 50,400.
- The technical report [[wanggptj]] gives 400 billion tokens from the Pile with 800 GB of text, the parallel placement of attention and feed-forward, the head dimension of 256 and rotary embeddings. The model card gives the exact 402 billion tokens over 383,500 steps. Where the two differ, the entry uses the model card's numbers for the released weights.
- The training configuration in the report's repository, `configs/6B_roto_256.json`, gives a learning rate of 0.00012, weight decay 0.1, a linear warmup of 3,000 steps, a cosine anneal of 300,000 steps to an end learning rate of 0.000012, a per-replica batch of 1 with 16 gradient-accumulation steps on 8 cores of a 256-core pod, and 350,000 total steps. The training code `device_train.py` builds the schedule with `util.gpt3_schedule`, a linear warmup followed by a cosine anneal, and the optimizer with `optax.scale_by_adam()` followed by `additive_weight_decay`, which is [[AdamW]]; `sequences_per_step` is 16 times (1 times 256 divided by 8), or 512 sequences of 2,048 tokens, which is 1,048,576 tokens per step. The configuration's 350,000 total steps differ from the model card's 383,500, and the entry uses the model card's number. No source states the training precision, so `precision` is left empty.
- The model is dense: the model card describes each layer as one feed-forward block and one self-attention block, and no cited source describes routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `active-parameters` is left empty rather than repeat `parameters`.
- The model card gives one count of 16 attention heads and does not state a number of key and value heads; the model uses [[Multi-head attention]], so each head has its own keys and values, but no source gives a separate number and `key-value-heads` is left empty.
- No cited source states where the normalization stands, how the blocks are connected or whether the model normalizes queries and keys before their product; `norm-placement`, `connection` and `qk-norm` are left empty. The configuration names layer normalization and the GELU activation, and those are the entries the note links.
- The model card says the model was trained on the Pile; [[gao2020pile]] describes the Pile as 825.18 GiB of English text in 22 components. The model card's evaluation table gives the dataset size as 825 GB.
- The model card gives the licence of the weights as Apache 2.0. The release is dated June 2021 from the technical report's post of 4 June 2021, which announces that GPT-J-6B has been released; no source gives the exact day.
- The model is pretrained only: the model card says it has not been fine-tuned for downstream contexts, and no cited source describes post-training, a reasoning mode or a model it was distilled from, so those properties are left empty.
- The model card writes `n_parameters`, `n_layers`, `d_model`, `d_ff`, `n_heads`, `d_head`, `n_ctx` and `n_vocab` for the quantities that this note calls parameters, layers, width, feed-forward width, attention heads, head dimension, context length and vocabulary.
