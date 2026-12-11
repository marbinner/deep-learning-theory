---
type: definition
kind: object
family: trained-model
summary: "Facebook AI's denoising sequence-to-sequence model of 2019, pre-trained by reconstructing documents from corrupted copies, on Hugging Face as facebook/bart-large."
axis: architecture
source: "[[lewis2020bart]]"
locator: "Section 2"
# Release
developer: Facebook AI
released:
open-weights: yes
license: apache-2.0
modalities: [text]
config: https://huggingface.co/facebook/bart-large/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension:
attention-heads: 16
key-value-heads:
vocabulary: 50265
context-length: 1024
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
norm-placement: post
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size: "8000 (the report does not give its unit)"
precision:
multi-token-prediction: no
data: "160 GB of news, books, stories and web text, the pre-training data of RoBERTa."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**BART** (Bidirectional and Auto-Regressive Transformers) is a denoising autoencoder that pre-trains a sequence-to-sequence model: a bidirectional encoder reads a document after a noising function $c$ has corrupted it, a left-to-right autoregressive decoder reconstructs the original, and pre-training minimizes the negative log likelihood of the original document,

$$\mathcal{L}(\theta) = -\sum_{i \in [T]} \log P_\theta(u_i \mid u_1, \dots, u_{i-1}, \tilde{x}),$$

where $u_1, \dots, u_T$ are the tokens of the document, $\tilde{x} = c(x)$ is the corrupted document, and $P_\theta$ is the distribution that the model with parameters $\theta$ assigns. This entry is the released `facebook/bart-large` checkpoint, the large model of the paper: 12 blocks in each of the encoder and the decoder, a width of 1,024, feed-forward layers of width 4,096, 16 attention heads, the byte-pair encoding of GPT-2 with 50,265 tokens and 1,024 positions, with GeLU activations and layer normalization after each sub-block. What is particular to it is that the noising function is arbitrary and may change the length of the input: the paper's best setting replaces spans of text, with lengths drawn from a Poisson distribution of mean 3, by a single mask token, and permutes the sentences, and the decoder is always trained on uncorrupted context, which the paper says reduces the mismatch between pre-training and generation. The large model was pre-trained for 500,000 steps with a batch size of 8,000 on 160 GB of news, books, stories and web text, with 30% of the tokens masked and all sentences permuted, and the paper reports that it matches RoBERTa on GLUE and SQuAD with comparable training resources and improves over previous work on summarization, dialogue and abstractive question answering, by up to 6 ROUGE points on XSum in the arXiv version and roughly 3.5 points in the published one.

> [!notation]
> - $c$ — the noising function: the random transformation applied to a document before it is given to the encoder.
> - $\tilde{x}$ — the corrupted document, the output of $c$ applied to the input $x$.
> - $T$ — the number of tokens in a document.
> - $u_i$ — the $i$-th token of a document.
> - $P_\theta$ — the probability that the model with parameters $\theta$ assigns to a token given the tokens before it and the corrupted document.

```quote
BART is a denoising autoencoder that maps a corrupted document to the original document it was derived from. It is implemented as a sequence-to-sequence model with a bidirectional encoder over corrupted text and a left-to-right autoregressive decoder. For pre-training, we optimize the negative log likelihood of the original document.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json` on the [model page](https://huggingface.co/facebook/bart-large): `encoder_layers` and `decoder_layers` are 12, `d_model` is 1024, `encoder_ffn_dim` and `decoder_ffn_dim` are 4096, `encoder_attention_heads` and `decoder_attention_heads` are 16, `vocab_size` is 50265, `max_position_embeddings` is 1024, `activation_function` is `gelu`, `normalize_before` is false and `init_std` is 0.02. The paper gives 12 layers in each of the encoder and the decoder, a hidden size of 1024, GeLU activations and the initialization of the parameters from a normal distribution of standard deviation 0.02 (Sections 2.1 and 5.1), and the model card describes the released model as a transformer encoder-decoder with a bidirectional encoder and an autoregressive decoder.
- `layers` is 24: the encoder and the decoder each have 12 blocks, so the model has 24 blocks in all.
- The paper gives no parameter count; it says only that BART contains roughly 10% more parameters than the equally sized BERT model, and the configuration file gives none either. `parameters` and `active-parameters` are left empty.
- The paper names no optimizer, no learning-rate schedule and no number format for pre-training; it says that dropout was disabled for the final 10% of the steps. `optimizer`, `schedule` and `precision` are left empty.
- The paper gives the pre-training data as 160 GB of text and no number of training tokens, and the configuration file gives no number of tokens either, so `training-tokens` is left empty.
- The paper calls the architecture the standard sequence-to-sequence Transformer of Vaswani et al. (2017) and, in its translation experiments, lists "BART positional embeddings" among the parameters that training updates, so the positions are learned rather than fixed sinusoids (Section 3.4); the configuration file gives 1,024 positions, and the entry names [[Learned absolute position embeddings]].
- No source cited here describes routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The configuration file gives no head dimension and no separate number of key and value heads. The paper uses the standard multi-head attention, in which every head has its own keys and values, so the number would be 16, but no source states it and `key-value-heads`, `head-dimension` and `tied-embeddings` are left empty.
- The [model card of facebook/bart-large](https://huggingface.co/facebook/bart-large) gives the licence as apache-2.0, the weights as downloadable and the language as English text, so `license` is apache-2.0, `open-weights` is yes and `modalities` is text; the card says that the model was first released in the fairseq repository, without a date, and the paper was first posted on arXiv on 29 October 2019. No source cited here gives a date for the release of the weights, so `released` is left empty.
- No source cited here describes post-training of the released checkpoint, a reasoning mode, or a model that it was distilled from; those properties are left empty. Fine-tuning on a task, which the paper describes in Section 3, is not post-training of the base model.
