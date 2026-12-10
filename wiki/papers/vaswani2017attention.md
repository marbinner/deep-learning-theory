---
type: paper
title: "Attention Is All You Need"
authors: [Ashish Vaswani, Noam Shazeer, Niki Parmar, Jakob Uszkoreit, Llion Jones, Aidan N. Gomez, Lukasz Kaiser, Illia Polosukhin]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.03762"
summary: Proposes the transformer, a sequence transduction model built from stacked self-attention and point-wise feed-forward layers alone, and reports state-of-the-art translation quality at a fraction of the training cost.
review: draft
---

## What it shows

- Defines the architecture: an encoder and a decoder of 6 identical layers, each a multi-head self-attention sub-layer and a position-wise feed-forward sub-layer, each wrapped in a residual connection and layer normalization; the decoder adds a masked attention sub-layer over the encoder output so that a prediction depends only on earlier positions.
- Defines scaled dot-product attention, $\mathrm{Attention}(Q, C, V) = \operatorname{softmax}(QC^\top / \sqrt{d_{\text{key}}}) V$ (this wiki's symbols for the source's `K` and `d_k`), and multi-head attention: $h$ heads on linear projections of the queries, keys and values, concatenated and projected again. The scaling is justified by a variance argument: if the entries of a query and a key are independent with mean zero and variance one, their dot product has variance $d_{\text{key}}$.
- Defines the position-wise feed-forward network $\mathrm{FFN}(x) = \max(0, xW_1 + b_1) W_2 + b_2$ with an inner dimension four times the model dimension, and the sinusoidal positional encoding added to the input embeddings.
- Compares layer types by complexity per layer, minimum number of sequential operations and maximum path length between two positions: self-attention is $O(n^2 \cdot d)$ per layer, $O(1)$ sequential operations and path length $O(1)$, against $O(n)$ sequential operations for a recurrent layer and $O(\log_k n)$ for a dilated convolution.
- Reports that the base model (65 million parameters) and the big model (213 million) reach 27.3 and 28.4 BLEU on WMT 2014 English-to-German and 38.1 and 41.8 on English-to-French, at a fraction of the training cost of the competing models; the paper's estimate of the training cost of the base model is $3.3 \cdot 10^{18}$ floating point operations.
- Reports a model variation study on the English-to-German development set: single-head attention is 0.9 BLEU worse than the best setting and quality also drops with too many heads; reducing the key dimension hurts; bigger models are better; dropout is very helpful; learned positional embeddings give nearly the same result as sinusoids.
- Reports that a four-layer transformer on WSJ constituency parsing reaches 91.3 F1 trained on the WSJ section alone and 92.7 semi-supervised.

> [!notation]
> - $Q$ — the matrix of queries, as in [[Scaled dot-product attention]].
> - $C$ — the matrix of keys, as in [[Scaled dot-product attention]].
> - $V$ — the matrix of values, as in [[Scaled dot-product attention]].
> - $h$ — the number of heads of a multi-head attention layer.
> - $d_{\text{key}}$ — the dimension of a query and of a key; the source writes `d_k`.
> - $d_{\text{model}}$ — the dimension of the token vectors; the source writes `d_model`.
> - $\mathrm{Attention}$ — the scaled dot-product attention, defined in [[Scaled dot-product attention]].
> - $\mathrm{FFN}$ — the position-wise feed-forward network, defined in [[Position-wise feed-forward network]].
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $W_1, W_2$ — the two weight matrices of the position-wise feed-forward network.
> - $b_1, b_2$ — the two bias vectors of the position-wise feed-forward network.

## Limits

The paper is a systems and experiments paper: it contains no theorem and no account of what attention computes during training. The interpretive claim about the attention maps is that individual heads learn to perform different tasks and many show behaviour related to the syntax and the semantics of the sentences, which the paper reads off a few examples in its appendix. The learning-rate schedule of Eq. (3) is tied to $d_{\text{model}}$, and the authors say the sinusoidal encoding was chosen because it *may* allow extrapolation to longer sequences, not because they show it does. The complexity comparison of Table 1 is a count of operations per layer, not a measurement of training time on a task.
