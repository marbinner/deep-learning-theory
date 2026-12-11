---
type: paper
title: "Convolutional Sequence to Sequence Learning"
authors: [Jonas Gehring, Michael Auli, David Grangier, Denis Yarats, Yann N. Dauphin]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning, PMLR 70:1243–1252"
arxiv: "1705.03122"
summary: A sequence-to-sequence model built only from convolutions and gated linear units, which adds an embedding of the absolute position to each input element and outperforms the recurrent models it compares with.
review: draft
---

## What it shows

- Defines the architecture: an encoder and a decoder of blocks, each block a one-dimensional convolution followed by a gated linear unit and wrapped in a residual connection, with a linear map between the embedding size and the size of the convolution output (Section 3.2).
- Defines the position embeddings: the absolute position of each input and output element is embedded in the same space as the word embeddings, and the position embedding is added to the word embedding to give the representation that enters the network (Section 3.1).
- Equips every decoder layer with its own attention module, whose conditional input is a weighted sum of the encoder outputs and of the input element representations and is added to the decoder state (Section 3.3).
- Sets the scale of the residual sum and of the attention by constants chosen to keep the variance of the activations, initializes all embeddings from a normal distribution with mean zero and standard deviation 0.1, and initializes the weights from a variance-preserving scheme adapted to the gated linear unit (Sections 3.4 and 3.5).
- Reports BLEU of 30.02 on WMT'16 English–Romanian, 1.9 above the previous best; 25.16 on WMT'14 English–German, 0.5 above the recurrent system it compares with; and 40.51 on WMT'14 English–French, 1.6 above it, with generation an order of magnitude faster on GPU and CPU (Tables 1 to 3).
- Removes the position embeddings as an ablation on WMT'14 English–German: BLEU falls from 21.7 to 21.2 when both the source and the target position embeddings are removed, and the paper notes that the embeddings restrict the maximum sentence length (Section 5.4, Table 4).

## Limits

The paper is an experiments paper: it states no theorem about what the architecture computes, and its comparisons are against numbers quoted from the papers of the systems it compares with, such as GNMT of Wu et al. (Section 5.1, Table 3). The ablation of the position embeddings is one task, with validation perplexity and BLEU as its measures; the paper reads it as showing that position embeddings are helpful but that the model still performs well without them, and as indicating that the models can learn relative position information within the contexts visible to the encoder and decoder networks, which can observe up to 27 and 25 words respectively (Section 5.4).
