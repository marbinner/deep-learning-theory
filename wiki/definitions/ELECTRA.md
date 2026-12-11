---
type: definition
kind: object
family: trained-model
aliases: [ELECTRA-Large, electra-large-discriminator]
summary: "Google's ELECTRA-Large, a bidirectional Transformer encoder of 2020 pre-trained as a discriminator that tells real tokens from replacements, on Hugging Face as google/electra-large-discriminator."
axis: architecture
source: "[[clark2020electra]]"
locator: "Sections 1 and 2"
# Release
developer: Google
released:
open-weights: yes
license: apache-2.0
modalities: [text]
config: https://huggingface.co/google/electra-large-discriminator/raw/main/config.json
# Size
parameters: 335e6
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension: 64
attention-heads: 16
key-value-heads:
vocabulary: 30522
context-length: 512
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 33e9
optimizer: "[[Adam]]"
schedule: "[[Linear warmup]]"
batch-size: "2048 (the paper gives no unit)"
precision:
multi-token-prediction:
data: "the XLNet pre-training data: 33B tokens of Wikipedia, BooksCorpus, ClueWeb, CommonCrawl and Gigaword"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ELECTRA** (Efficiently Learning an Encoder that Classifies Token Replacements Accurately) is a bidirectional [[Transformers|Transformer]] text encoder that is pre-trained as a discriminator rather than as a generator: a small masked language model, the generator, replaces a random subset of the tokens of an input sequence — a quarter of them for this model — with tokens it samples, and the encoder, the discriminator, is trained to say for every position whether the token standing there is the original one or a replacement, so that it learns from every token of a sequence and not only from the masked subset that a masked language model predicts. This entry is the released `google/electra-large-discriminator` checkpoint, the large model of the paper, which is the size of BERT-Large: 24 blocks, a residual stream 1,024 wide, feed-forward layers of width 4,096, 16 attention heads of width 64, a vocabulary of 30,522 tokens and 512 positions, with GeLU activations, layer normalization and residual connections as in BERT. What is particular to it is the objective: the discriminator's loss is the binary cross-entropy of its estimate at every position of the corrupted sequence,

$$\mathcal{L}_{\mathrm{Disc}} = \mathbb{E}\left[ \sum_{i} -\mathbf{1}\{\tilde{x}_i = x_i\} \log D_i - \mathbf{1}\{\tilde{x}_i \neq x_i\} \log (1 - D_i) \right],$$

where the sum runs over the positions $i$ of the sequence, $x_i$ is the $i$-th token of the input, $\tilde{x}_i$ the token standing at position $i$ of the corrupted sequence, which is the input token where the generator left it and its sample where it replaced it, and $D_i$ the discriminator's estimated probability that the token there is real; a token that the generator happened to sample correctly counts as real. The generator is a masked language model a quarter of the discriminator's size, trained with maximum likelihood rather than to fool the discriminator, the two are trained jointly with the discriminator's loss weighted by 50, and the generator is thrown out after pre-training so that only the discriminator is fine-tuned. On the GLUE dev set the paper reports 89.0 for this size after 400k steps and 89.5 after 1.75M steps, and the longer-trained model sets a new state of the art on SQuAD 2.0.

> [!notation]
> - $D_i$ — the discriminator's estimated probability that the token at position $i$ of the corrupted sequence is an original token and not a replacement.
> - $\tilde{x}_i$ — the token at position $i$ of the corrupted sequence: the input token where the generator left it, and the generator's sample where it replaced it.

```quote
As an alternative, we propose replaced token detection, a pre-training task in which the model learns to distinguish real input tokens from plausible but synthetically generated replacements.
Instead of masking, our method corrupts the input by replacing some tokens with samples from a proposal distribution, which is typically the output of a small masked language model.
This corruption procedure solves a mismatch in BERT (although not in XLNet) where the network sees artificial [MASK] tokens during pre-training but not when being fine-tuned on downstream tasks.
We then pre-train the network as a discriminator that predicts for every token whether it is an original or a replacement.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json` on the [model page](https://huggingface.co/google/electra-large-discriminator): `num_hidden_layers` is 24, `hidden_size` 1024, `embedding_size` 1024, `intermediate_size` 4096, `num_attention_heads` 16, `vocab_size` 30522, `max_position_embeddings` 512, `hidden_act` `gelu` and `position_embedding_type` `absolute`. They agree with the Large column of Table 6 of the paper, which gives 24 layers, a hidden size of 1024, a feed-forward inner width of 4096, 16 attention heads of size 64 and an embedding size of 1024, and with the paper's statement that its ELECTRA-Large models are the same size as BERT-Large (Section 3.4).
- `parameters` is 335e6, the count the paper gives for ELECTRA-Large in Table 2; Table 8 gives 330M for the model trained for 1.75M steps. No source cited here gives the parameter count of the released checkpoint itself, and the entry takes the paper's figure for the size.
- The paper does not say which of its two large runs the released weights are, and no source cited here gives a date for their release: the paper says that code and pre-trained weights will be released at a GitHub address, and the model card gives no date. `released` is left empty. The paper was first posted on arXiv on 23 March 2020.
- `optimizer` is [[Adam]]: Table 6 lists Adam with epsilon 1e-6, decay rates 0.9 and 0.999 and weight decay 0.01, for the three sizes. `schedule` is [[Linear warmup]]: Table 6 gives a linear learning-rate decay and 10,000 warmup steps.
- `training-tokens` is 33e9, the size of the XLNet pre-training data that the paper uses for its Large models, which it says extends the BERT dataset to 33B tokens (Section 3.1); `data` names the five corpora it lists. `batch-size` is 2048, which the paper gives without a unit (Section 3.4 and Table 6).
- `activation` is [[GELU]] and `positional-encoding` is [[Learned absolute position embeddings]], from `hidden_act` and `position_embedding_type` in the configuration file; the paper says only that the architecture and most hyperparameters are BERT's (Section 3.1).
- `norm-placement` is left empty: the configuration file has no key for it, and the paper says only that the architecture is BERT's.
- `tied-embeddings` is left empty: the paper ties the token and positional embeddings of the generator with those of the discriminator, and the input and output token embeddings of the generator, and says nothing of the discriminator's input and output embeddings; the configuration file does not say either.
- `key-value-heads` is left empty: the paper uses the multi-head attention of BERT, in which every head has its own keys and values, so the number would be 16, but no source cited here states it.
- No source cited here describes routed experts, a layer pattern, normalized queries and keys, a number format for pre-training, a multi-token objective, post-training, a reasoning mode or a model that these weights were distilled from; those properties are left empty. Fine-tuning on a downstream task, which the paper describes in Section 3 and Appendix B, is not post-training of the base model.
- `license` is apache-2.0, `modalities` is text and `open-weights` is yes, from the [model card](https://huggingface.co/google/electra-large-discriminator) of the released weights. `developer` is Google: the weights are published in Google's organisation on Hugging Face, and the paper's authors are at Stanford University and Google Brain.
