---
type: definition
kind: object
family: trained-model
summary: "OpenAI's first transformer-based language model, a 12-layer decoder-only Transformer of 2018 pretrained on BooksCorpus and fine-tuned for each language-understanding task."
axis: architecture
source: "[[Improving Language Understanding by Generative Pre-Training]]"
locator: "Sections 3.1 and 4.1"
# Release
developer: OpenAI
released: "2018-06-11"
open-weights: yes
license: "MIT License"
modalities: text
config: https://huggingface.co/openai-community/openai-gpt/raw/main/config.json
# Size
parameters: 1.16534784e8
active-parameters:
layers: 12
width: 768
ffn-width: 3072
head-dimension:
attention-heads: 12
key-value-heads:
vocabulary: 40478
context-length: 512
tied-embeddings: yes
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
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "64 sequences of 512 tokens (32,768 tokens)"
precision:
multi-token-prediction: no
data: "BooksCorpus: over 7,000 unique unpublished books from a variety of genres including Adventure, Fantasy and Romance, with long stretches of contiguous text."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-1** is OpenAI's first transformer-based language model, a 12-layer decoder-only Transformer of width 768 with 12 attention heads and feed-forward blocks of width 3072, released in June 2018 and trained to predict the next token on BooksCorpus before being fine-tuned for each language-understanding task, with a task-specific input transformation where the task has structured inputs. For a text $u_1, \dots, u_N$ of $N$ tokens it models

$$\mathbb{P}(u_1, \dots, u_N) = \prod_i \mathbb{P}(u_i \mid u_{i-k}, \dots, u_{i-1}),$$

where the product runs over the positions $i = 1, \dots, N$, $k$ is the context window of 512 tokens, and $\mathbb{P}$ is the probability that the network assigns; the parameters $\theta$ are trained by maximizing the log-likelihood $\sum_i \log \mathbb{P}(u_i \mid u_{i-k}, \dots, u_{i-1}; \theta)$ over the corpus. The model uses [[Multi-head attention]], the [[GELU]] activation, [[Layer normalization (definition)|layer normalization]] throughout, [[Learned absolute position embeddings|learned position embeddings]] and a byte-pair-encoding vocabulary of 40,478 tokens, and it computes its output distribution with the transpose of the token embedding matrix, so the input and output embeddings are tied. It was pretrained for 100 epochs on minibatches of 64 sequences of 512 tokens with [[Adam]] at a maximum learning rate of $2.5 \times 10^{-4}$, a linear warmup over the first 2,000 updates and a [[Cosine decay|cosine decay]] to zero, and with a modified L2 regularization of coefficient 0.01 on all non-bias and non-gain weights. Fine-tuning adds a linear output layer and, for most tasks, uses a learning rate of $6.25 \times 10^{-5}$ for 3 epochs, with the language-modeling objective kept as an auxiliary term weighted by 0.5. The report states that the model improves the state of the art on 9 of the 12 tasks it studies, by 8.9 points on the Story Cloze Test, 5.7 on [[RACE]] and 1.5 on MultiNLI.

> [!notation]
> - $N$ — the number of tokens in a sequence.
> - $u$ — a token of a sequence, at position $i$ written $u_i$.

```quote
Our model largely follows the original transformer work [62]. We trained a 12-layer decoder-only transformer with masked self-attention heads (768 dimensional states and 12 attention heads). For the position-wise feed-forward networks, we used 3072 dimensional inner states. We used the Adam optimization scheme [27] with a max learning rate of 2.5e-4. The learning rate was increased linearly from zero over the first 2000 updates and annealed to 0 using a cosine schedule. We train for 100 epochs on minibatches of 64 randomly sampled, contiguous sequences of 512 tokens. Since layernorm [2] is used extensively throughout the model, a simple weight initialization of N(0,0.02) was sufficient. We used a bytepair encoding (BPE) vocabulary with 40,000 merges [53] and residual, embedding, and attention dropouts with a rate of 0.1 for regularization. We also employed a modified version of L2 regularization proposed in [37], with w = 0.01 on all non bias or gain weights. For the activation function, we used the Gaussian Error Linear Unit (GELU) [18]. We used learned position embeddings instead of the sinusoidal version proposed in the original work.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, [openai-community/openai-gpt](https://huggingface.co/openai-community/openai-gpt): 12 layers, a width of 768, 12 attention heads, a vocabulary of 40,478 tokens, 512 positions and the activation `gelu`. The configuration agrees with Section 4.1 of the report on the depth, the width and the heads; the feed-forward width of 3,072 is from the report. The report gives a byte-pair-encoding vocabulary with 40,000 merges; the configuration gives `vocab_size` 40,478, and the entry uses the configuration, which describes the released weights.
- The report and the model card give no exact parameter count: the model card's metadata rounds it to 0.1 billion. The entry uses the sum of the tensor shapes in `params_shapes.json` of the released code, 116,534,784, which counts the 512 × 768 position embeddings, the 40,478 × 768 token embeddings and 12 blocks of attention and feed-forward weights with their biases and layer-normalization gains and shifts.
- Equation 2 of the report computes the output distribution with the transpose of the token embedding matrix, and the released code does the same (`tf.matmul(lm_h, we, transpose_b=True)`), so the input and output embeddings are tied.
- The released code applies layer normalization after each residual addition (`n = norm(x+a, 'ln_1')` and `h = norm(n+m, 'ln_2')` in `train.py`). The property `norm-placement` is `post`.
- The learning rate is raised linearly from zero over the first 2,000 updates and then decayed along a cosine curve to zero; `schedule` names the [[Cosine decay]], the shape of the decay, and the warmup is described here and in the body.
- The report gives no head dimension and the configuration gives none; the configuration's width of 768 over 12 heads gives 64. The property is left empty rather than filled with a number that no source states.
- The model uses [[Multi-head attention]], so each head has its own keys and values, but no source states a number of key and value heads; `key-value-heads` is left empty.
- All 12 blocks use full multi-head attention; no source describes an alternation of token mixers, so `layer-pattern` is left empty.
- No source describes query-key normalization, a number format, a number of training tokens or a reasoning mode; those properties are left empty. The report gives 100 epochs and a batch size but not the number of tokens in BooksCorpus.
- The model is dense: no source describes routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The paper fine-tunes a separate linear classifier for each task; the catalogue has no entry for supervised fine-tuning, so `post-training` is left empty, and `distilled-from` is left empty because no source names a model it was distilled from.
- The release date is that of OpenAI's announcement of 11 June 2018, [[Improving language understanding with unsupervised learning]], which says that the model is being released; the report is a preprint and gives no date. [[OpenAI GPT 1 model card]] gives the MIT License.
- The report writes `n` for the number of tokens in the corpus (Eq. 1) and for the number of layers (Eq. 2); this note writes $N$ for the number of tokens and states the depth as 12. The report writes `Θ` for the parameters, which this note writes $\theta$, the wiki's symbol for all trainable parameters.
