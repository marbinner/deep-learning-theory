---
type: paper
title: "Attention Is All You Need"
authors: [Ashish Vaswani, Noam Shazeer, Niki Parmar, Jakob Uszkoreit, Llion Jones, Aidan N. Gomez, Lukasz Kaiser, Illia Polosukhin]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.03762"
summary: "Introduces the Transformer, a sequence model built entirely from multi-head scaled dot-product attention, dispensing with recurrence and convolutions, and defines that attention layer."
review: draft
---

## What it shows

- Proposes the Transformer, the first sequence transduction model that relies entirely on self-attention to compute its representations, dispensing with recurrence and convolutions; each of its layers is a multi-head self-attention sub-layer followed by a position-wise feed-forward network, with residual connections and layer normalization.
- Defines scaled dot-product attention, the layer the whole paper builds on: the values are weighted by the softmax of the scaled dot products of the queries with the keys, and the scale keeps the dot products from growing with the key dimension (see [[Scaled dot-product attention]] for the definition in this wiki's notation).
- Defines multi-head attention: several attention functions run in parallel on linear projections of the queries, keys and values into smaller subspaces, and their outputs are concatenated and projected again, so that the model attends jointly to information from different representation subspaces at different positions.
- Motivates self-attention over recurrent and convolutional layers by three quantities (their Table 1): per-layer computational complexity, a constant number of sequential operations, and a constant maximum path length between any two positions.
- Reports state-of-the-art machine translation: 28.4 BLEU on WMT 2014 English-to-German and 41.8 on WMT 2014 English-to-French with less training compute than previous best models, and shows the architecture generalizes to English constituency parsing.

## Limits

The paper defines and motivates the mechanism and demonstrates it empirically on translation and parsing; it gives no theory of what an attention layer computes or what it learns. Its complexity advantage of self-attention over recurrent layers holds only when the sequence length is smaller than the representation dimension, which the authors note is the case for sentence representations; the quadratic cost in the sequence length is theirs to pay, and later work (for example [[katharopoulos2020transformers]]) linearizes it. The attention visualizations of their appendix are presented as examples of the attention distributions, and the paper itself notes that individual heads learn different tasks.
