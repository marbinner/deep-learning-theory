---
type: paper
title: "Representation Degeneration Problem in Training Natural Language Generation Models"
authors: ["Jun Gao", "Di He", "Xu Tan", "Tao Qin", "Liwei Wang", "Tie-Yan Liu"]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1907.12009"
summary: "Observes that in generation models trained by likelihood maximisation with tied embeddings the word vectors lie in a narrow cone with positive pairwise cosines, and adds a cosine regulariser."
review: draft
---

## What it shows

- Observes, in a base transformer trained on WMT 2014 English-German to 27.3 BLEU, that the tied embedding matrix holds word vectors clustered in a narrow cone with a positive cosine for almost every pair of words, where the same matrix read from word2vec and the softmax parameters of a two-layer convolutional classifier on MNIST are spread around the origin, and reports the observations to be similar in an LSTM model (Section 3, Figure 1).
- Notes the dual role of the tied matrix, as the input of the first layer and the weights of the last, and attributes the observation to the optimization of low-frequency words, more than 90 per cent of the words of the corpus having a frequency below $10^{-4}$ (Section 2, Section 4).
- Proves that when the convex hull of the hidden states does not contain the origin, a word that does not occur has an optimal row of infinite norm, reached along a uniformly negative direction, and that the set of such directions is convex (Theorem 1 and Theorem 2).
- Proves that for two rare words whose loss pieces overlap, the optimum of the loss restricted to the samples without the word is within a bound of the optimum of the full loss, and conjectures from it that the two rows end up close to each other, which it reports as observed (Theorem 3 and the discussion after it).
- Adds to the maximum-likelihood loss the sum of the cosines of every pair of word vectors, shows that the regulariser equals the squared norm of the sum of the normalized rows minus the vocabulary size and so costs time linear in the vocabulary (Section 5, Appendix B), and reports test perplexity improved by 0.8, 1.7 and 2.0 in the three settings of the language-model comparison, BLEU by 1.08 and 0.93 on WMT 2014 English-German and German-English and by 0.54 on the big transformer (Section 6.2, Table 1, Table 2).

## Limits

- The narrow cone is measured by a rank-2 singular value projection of one trained transformer on one task; the paper says the observations are similar in an LSTM model but shows no projection of it.
- The divergence theorem is about a word that does not occur in the corpus, which does not happen in a model trained on it, and about its row with no regularization; the extension to rare words is a perturbation bound whose constant depends on a bound of the other piece of the loss.
- The existence of a uniformly negative direction is argued to hold almost surely under layer normalization, not proved for the trained models of the experiments.
- The perplexity and BLEU improvements come from adding one term to the loss of the same architecture; the paper reports no experiment that ties and unties the embeddings, so it does not measure what tying costs.