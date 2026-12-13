---
type: definition
kind: object
family: trained-model
aliases: [deberta-base, microsoft/deberta-base]
summary: "Microsoft's 2020 BERT-family encoder whose disentangled attention scores every token pair from separate content and relative-position vectors, and whose enhanced mask decoder adds absolute positions just before predicting the masked tokens."
axis: architecture
source: "[[he2021deberta]]"
locator: "Sections 3 and 5.1.2"
# Release
developer: Microsoft
released: "2020-06"
open-weights: yes
license: mit
modalities: [text]
config: https://huggingface.co/microsoft/deberta-base/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 12
width: 768
ffn-width: 3072
head-dimension: 64
attention-heads: 12
key-value-heads:
vocabulary: 50265
context-length: 512
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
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
schedule: "[[Linear warmup]]"
batch-size: "2048 sequences"
precision:
multi-token-prediction:
data: "Wikipedia (12GB), BookCorpus (6GB), OpenWebText (38GB) and STORIES (31GB); about 78G after deduplication"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DeBERTa** (Decoding-enhanced BERT with disentangled attention) is Microsoft's 2020 encoder of the [[BERT]] family, pre-trained by masked language modelling — masking 15% of the tokens of each sequence at random and predicting them from their context, with span masking (span size up to three) added as an additional masking strategy — and fine-tuned on downstream tasks. This entry is the `microsoft/deberta-base` checkpoint, the base size the paper reports as 12 Transformer blocks of width 768 and 12 attention heads, with a feed-forward inner size of 3072 and a context of 512 tokens. What sets it apart from BERT is its disentangled attention: every token is carried by a content vector and a table of relative-position vectors, and the score of each pair of tokens is the sum of a content-to-content, a content-to-position and a position-to-content term, the position-to-position term having been removed. Its pre-training adds an enhanced mask decoder: absolute positions enter only in the decoding layers, after all Transformer layers and before the softmax that predicts the masked tokens. In one head of one layer, on a sequence of $N$ token vectors collected in the $N \times d_{\mathrm{model}}$ matrix $\mathbf{H}$, with $\mathbf{P}$ the shared table of relative-position embeddings, the score of the pair of tokens at positions $i$ and $j$ and the output of the attention are

$$\mathrm{A}_{i,j} = \mathrm{Q}_{i}\,{\mathrm{K}_{j}}^{\top} + \mathrm{Q}_{i}\,{\mathrm{K}_{\delta(i,j)}}^{\top} + \mathrm{K}_{j}\,{\mathrm{Q}_{\delta(j,i)}}^{\top}, \qquad \mathrm{O} = \mathrm{softmax}\left(\frac{\mathrm{A}}{\sqrt{3\,d_{\mathrm{model}}}}\right) \mathrm{V},$$

```quote
The first is the disentangled attention mechanism, where each word is represented using two vectors that encode its content and position, respectively, and the attention weights among words are computed using disentangled matrices on their contents and relative positions, respectively. [...] In our experiments, we set the maximum relative distance $k$ to 512 for pre-training. [...] Second, an enhanced mask decoder is used to incorporate absolute positions in the decoding layer to predict the masked tokens in model pre-training. [...] In DeBERTa, we incorporate them right after all the Transformer layers but before the softmax layer for masked token prediction, as shown in Figure 2.
```

> [!notation]
> - $N$ — the number of tokens in the sequence.
> - $d_{\mathrm{model}}$ — the dimension of the token vectors, the width of the layer; the dimension $d$ of the source.
> - $\mathbf{H}$ — the input: the $N \times d_{\mathrm{model}}$ matrix whose rows are the content vectors of the tokens; the hidden vectors of the source, which it writes `bm{H}`.
> - $\mathbf{P}$ — the table of relative-position embedding vectors, $\mathbf{P} \in \mathbb{R}^{2\kappa \times d_{\mathrm{model}}}$, shared across all layers; the source writes `bm{P}`.
> - $\delta(i,j)$ — the relative distance from the token at position $i$ to the token at position $j$, in $[0, 2\kappa)$, as in Equation 3 of the source: the offset $i - j + \kappa$ clipped to the range $[0, 2\kappa)$.
> - $\kappa$ — the maximum relative distance, 512 in the pre-training of the paper; the source writes it `k`.
> - $\mathrm{A}$ — the score matrix: its entry $\mathrm{A}_{i,j}$ is the attention score from the token at position $i$ to the token at position $j$, before the softmax; the source writes it `bm{\tilde{A}}`, and its entry `bm{\tilde{A}_{i,j}}`.
> - $\mathrm{Q}$ — the content queries and the relative-position queries: $\mathrm{Q}_{i}$ is the content query of the token at position $i$, row $i$ of $\mathbf{H} M^{\mathrm{qc}}$; $\mathrm{Q}_{\delta(j,i)}$ is the relative-position query of the relative distance $\delta(j,i)$, row $\delta(j,i)$ of $\mathbf{P} M^{\mathrm{qr}}$.
> - $\mathrm{K}$ — the content keys and the relative-position keys: $\mathrm{K}_{j}$ is the content key of the token at position $j$, row $j$ of $\mathbf{H} M^{\mathrm{kc}}$; $\mathrm{K}_{\delta(i,j)}$ is the relative-position key of the relative distance $\delta(i,j)$, row $\delta(i,j)$ of $\mathbf{P} M^{\mathrm{kr}}$.
> - $\mathrm{V}$ — the content values: the matrix $\mathbf{H} M^{\mathrm{vc}}$, row $j$ the value of token $j$.
> - $M$ — the learned projections of the layer: $M^{\mathrm{qc}}$, $M^{\mathrm{kc}}$, $M^{\mathrm{vc}}$ the content query, key and value projections, and $M^{\mathrm{qr}}$, $M^{\mathrm{kr}}$ the relative-position query and key projections, each in $\mathbb{R}^{d_{\mathrm{model}} \times d_{\mathrm{model}}}$; the source writes them `W_{q,c}`, `W_{k,c}`, `W_{v,c}`, `W_{q,r}`, `W_{k,r}`.
> - $\mathrm{O}$ — the output of the self-attention, in $\mathbb{R}^{N \times d_{\mathrm{model}}}$; the source writes `bm{H_{o}}`.
> - $\mathrm{softmax}$ — the softmax of a row of scores: it exponentiates each entry and divides by the sum, and is taken row by row over the $N$ keys.

## Remarks

- The numbers of the size come from the two sources the repository points to, and they agree. The paper reports the base model as 12 layers of hidden size 768 and 12 heads (Section 5.1.2), with a feed-forward inner hidden size of 3072 and 12 heads of dimension 64 (Table 8); the context of 512 comes from the released configuration's `max_position_embeddings = 512`, which the paper does not state — the only 512s the paper gives are the maximum relative distance (Section 3.1.1) and a long-sequence experiment on RACE (Appendix A.5). The published configuration file `microsoft/deberta-base` gives `num_hidden_layers = 12`, `hidden_size = 768`, `intermediate_size = 3072`, `num_attention_heads = 12`, `vocab_size = 50265` and `max_position_embeddings = 512`. The entry gives the configuration's vocabulary number, the vocabulary of the released weights, which the paper does not state: the paper's experiments used the BPE vocabulary of Radford et al. (2019) and Liu et al. (2019c) (Section 5.1.1), and the repository's own training configuration of the base model sets `vocab_size = 128100` (`experiments/language_model/deberta_base.json`), while the released checkpoint carries a 50265-token vocabulary.
- The paper's base model adds no position embedding to its input: each token is represented by its content vector alone, and the position information reaches the attention through the content-to-position and position-to-content terms of Equation 4, which read the shared table $\mathbf{P}$ of relative-distance embeddings; the released configuration sets `position_biased_input: false` and `relative_attention: true` with `pos_att_type: "c2p|p2c"`. The maximum relative distance is $\kappa = 512$ (Section 3.1.1). The wiki has no entry for this relative-position scheme: [[Relative position representations]] adds learned vectors to the key and the value of each pair inside a single head, and the [[T5 relative position bias]] adds one learned scalar per offset bucket; DeBERTa's table $\mathbf{P}$ is shared across all layers and enters through the projections $M^{\mathrm{qr}}$ and $M^{\mathrm{kr}}$, so the entry leaves `positional-encoding` empty and names the missing entry. The same is true of the token mixer: the disentangled attention is its own mechanism, not the [[Multi-head attention]] its blocks use as their base, and no entry of the family exists for it, so `token-mixer` is left empty.
- The paper does not state the number of parameters of the base model. The ablation Table 13 lists "DeBERTa-base 134M" among the sizes on which the modifications of the 1.5B model were tested, and Appendix A.7 counts the additional parameters of the disentangled attention as $2L d^{2} + 2\kappa d$, about 14M on the base model (a 12% increase); the released checkpoint's own count is not stated in the paper or on the model card, so `parameters` is left empty.
- The blocks are those of a Transformer encoder: one query, key and value per head, a position-wise feed-forward network of width 3072 with the [[GELU]] activation, [[Layer normalization (definition)]] after each sublayer's residual addition and a [[Residual connection]] around each sublayer. The paper does not say where the normalization stands, and the entry reads `norm-placement: post` from the released implementation, where each sublayer is followed by its own layer normalization after the residual addition — one after the attention and one after the feed-forward. The source does not disclose a QK-norm, tied input and output embeddings, or a key and value head count beyond the 12 heads, and those properties are left empty.
- The pre-training uses [[Adam]] with weight decay 0.01 (the paper cites Adam of Kingma and Ba (2014) with the weight decay of Loshchilov and Hutter (2018) and does not say whether the decay is decoupled, so the entry names [[Adam]] and leaves the choice open), a learning rate of 2e-4, a warmup over the first 10,000 steps and a linear decay after it ([[Linear warmup]]), a batch of 2048 sequences for 1M steps, and 15% of the tokens masked (Section 2.2; the paper follows [[RoBERTa]] in using dynamic data batching and adds span masking up to size 3, Appendix A.3). The base model was trained on 4 DGX-2 nodes with 64 V100 GPUs in 10 days. The paper states the size of the data in bytes and in training samples — two billion samples for the large models at one million steps with 2K samples per step (Section 5.1.1) — but not in tokens, so `training-tokens` is left empty.
- The paper does not state a training precision, a multi-token-prediction objective or a post-training method that the `post-training` property can take. The fine-tuning method of Section 4, SiFT — a virtual adversarial training on the normalized word embeddings — is applied only to the DeBERTa1.5B model, on both the SuperGLUE test set and the GLUE development set, and the wiki has no entry for it; those properties are left empty.
- The released weights were committed to Hugging Face as `microsoft/deberta-base` in June 2020, weeks after the arXiv submission of June 5, 2020, under the MIT licence the model card states; the paper says the pre-trained models and the source code were released at https://github.com/microsoft/DeBERTa.