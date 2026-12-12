---
type: definition
kind: object
family: trained-model
summary: "EleutherAI's GPT-3-like autoregressive language models of 2021, trained on the Pile and released with open weights; the entry describes the 2.7-billion-parameter member."
axis: architecture
source: "[[eleutheragneocard]]"
locator: "Model Description; Training data; Training procedure"
# Release
developer: EleutherAI
released: "2021-03-21"
open-weights: yes
license: MIT
modalities: text
config: https://huggingface.co/EleutherAI/gpt-neo-2.7B/raw/main/config.json
# Size
parameters: 2718416416
active-parameters:
layers: 32
width: 2560
ffn-width: 10240
head-dimension: 128
attention-heads: 20
key-value-heads:
vocabulary: 50257
context-length: 2048
tied-embeddings: yes
# Attention
token-mixer: ["[[Multi-head attention]]", "[[Sliding-window attention]]"]
layer-pattern: "1 global attention : 1 local attention over 256 tokens"
positional-encoding: "[[Learned absolute position embeddings]]"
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
training-tokens: 420000000000
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "1,048,576 tokens (512 sequences of 2,048 tokens)"
precision:
multi-token-prediction: no
data: "The Pile: an 825.18 GiB English text corpus of 22 components, created by EleutherAI."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-Neo** is EleutherAI's class of GPT-3-like autoregressive language models of 2021, trained on the Pile and released with open weights; this entry describes the largest of the two released pre-trained checkpoints, GPT-Neo 2.7B, whose 2,718,416,416 parameters the released weights give. Its 32 blocks alternate global multi-head attention and local sliding-window attention over a window of 256 tokens, in every other layer; positions enter through learned absolute position embeddings added to the token embeddings, the blocks are pre-normalized with layer normalization joined by residual connections, and the feed-forward blocks have width 10,240 and use the [[GELU]] activation. For a text $u_1, \dots, u_N$ of $N$ tokens the model assigns

$$P(u_1, \dots, u_N) = \prod_{i \le N} P(u_i \mid u_1, \dots, u_{i-1}),$$

where the product runs over the $N$ positions, and it was trained to maximize this probability on 420 billion tokens of the Pile over 400,000 steps, with [[AdamW]] and a linear warmup followed by a [[Cosine decay|cosine decay]] of the learning rate. The released weights are the checkpoint of 21 March 2021, released under the MIT licence; the model is a pretrained model, and the model card states that its core functionality is predicting the next token.

> [!notation]
> - $P$ — the probability that the model assigns to a sequence of tokens.
> - $N$ — the number of tokens in a sequence.
> - $u$ — a token of a sequence, at position $i$ written $u_i$.

```quote
GPT-Neo 2.7B is a transformer model designed using EleutherAI's replication of the GPT-3 architecture. GPT-Neo refers to the class of models, while 2.7B represents the number of parameters of this particular pre-trained model. [...] This model was trained for 420 billion tokens over 400,000 steps. It was trained as a masked autoregressive language model, using cross-entropy loss.
```

## Remarks

- The plan describes GPT-Neo as a class of models, and the entry follows the model card's reading: "GPT-Neo refers to the class of models, while 2.7B represents the number of parameters of this particular pre-trained model". The size properties here are those of GPT-Neo 2.7B, the released checkpoint the plan points to; the smaller released checkpoint, GPT-Neo 1.3B, has its own configuration, which gives 24 layers, a width of 2,048, 16 heads and the same alternating attention.
- The numbers of the architecture are those of the configuration file of the released weights, which gives `num_layers` 32, `hidden_size` 2560, `num_heads` 20, `max_position_embeddings` 2048, `vocab_size` 50257, `activation_function` `gelu_new` and `intermediate_size` null. The null feed-forward width is the default of the implementation, four times the width, 10,240, which the released weights carry: the safetensors index of the repository gives a feed-forward matrix of 10,240 by 2,560, and the head dimension is the width divided by the number of heads, 128.
- The exact parameter count 2,718,416,416 is the sum over the tensors of `model.safetensors` of the released repository, read from its safetensors index; the model card rounds the name to 2.7B. The index also shows the input embedding `wte` of 50,257 by 2,560 with no separate output matrix, and the attention masks of the 16 local layers stored as bytes: the input embedding and the output layer share their weights, and `tied-embeddings` records it. The codebase ties the logits to `wte` unless the configuration sets `no_weight_tie`, which `configs/gpt3_2-7B_256.json` does not set, and the index of the 1.3B checkpoint has no output tensor of its own either. The 1.3B checkpoint carries 1,365,907,480 parameters in the same way.
- The configuration gives `attention_types` as 16 pairs of `global` and `local`, with `window_size` 256: the local layers attend over a sliding window of 256 positions, which the entry links to [[Sliding-window attention]], and the global layers are [[Multi-head attention]] over the whole context. The implementation of the codebase builds the local layers with a built-in autoregressive masking and a default radius of 256, and the global layers with the standard masked attention; neither the model card nor the configuration states the pattern in words, and the entry reads it from the released configuration. The codebase's training configuration for the 2.7B size, `configs/gpt3_2-7B_256.json`, sets `attention_types` to all-global, so the released weights and that configuration disagree; the entry follows the configuration of the released weights, as the plan says.
- The implementation adds a learned absolute position embedding, `wpe`, to the token embedding before the first block, and the released weights carry a `wpe` matrix of 2,048 by 2,560; the entry links [[Learned absolute position embeddings]]. No source states whether queries and keys are normalized before their product, so `qk-norm` is left empty.
- The model is dense: the model card names no mixture of experts, the configuration has no key for them, and the codebase's mixture-of-experts option is not set for the released sizes, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `active-parameters` is left empty rather than repeat `parameters`.
- The training facts are the model card's: 420 billion tokens over 400,000 steps, the Pile as the data, cross-entropy loss. The batch of 1,048,576 tokens per step is the codebase's: the training configuration for the 2.7B size sets `train_batch_size` 512 sequences and `n_ctx` 2048, and its schedule is a linear warmup of 3,000 steps followed by a cosine decay to a tenth of the peak learning rate, with weight decay 0.1, which the codebase's optimizer applies to the parameters directly, outside the adaptive step, so the entry links [[AdamW]] and [[Cosine decay]]. The configuration's learning rate is 0.00016 and its `train_steps` is 286,150; the configuration's dataset entry is `openwebtext-documents`, an earlier dataset of the codebase, while the model card states that the released model was trained on the Pile, and the entry follows the model card.
- The model card does not state the number format of training, and the released weights are stored in float32; `precision` is left empty. The codebase's training configuration for the 2.7B size sets no `precision` key, and the codebase has no training configuration for the released 1.3B size: its `configs/` directory at the tag `v1.1` holds no file of that size, and the configuration nearest to it, `configs/gpt3_XL_256_Pile.json`, has 32 heads where the released 1.3B configuration gives 16. No source states what the released 2.7B checkpoint was trained with.
- The card's words "masked autoregressive" describe the autoregressive objective with its causal mask, which the model card also calls predicting the next token; `multi-token-prediction` is `no` because no source says the model predicts more than the next token. The card states no post-training, and no source names one, so `post-training`, `reasoning-mode` and `distilled-from` are left empty.
- The licence is MIT: the repository metadata of the released weights on Hugging Face says `mit`, and the codebase's LICENSE file is the MIT licence, copyright 2020 EleutherAI. The Hugging Face repositories of the two checkpoints were created on 2 March 2022, but the weights were first released on 21 March 2021, the date the codebase's README announces the two pretrained models, and `released` carries that date.
- The GPT-Neo models have no technical report: the closest publication is the Zenodo record of the codebase, "GPT-Neo: Large Scale Autoregressive Language Modeling with Mesh-Tensorflow", DOI 10.5281/zenodo.5297715, which the model card's BibTeX entry gives; the entry cites the model card, and the training facts of the codebase are read from its repository at the tag `v1.1`.
