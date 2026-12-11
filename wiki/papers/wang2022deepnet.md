---
type: paper
title: "DeepNet: Scaling Transformers to 1,000 Layers"
authors:
  - Hongyu Wang
  - Shuming Ma
  - Li Dong
  - Shaohan Huang
  - Dongdong Zhang
  - Furu Wei
year: 2024
venue: "IEEE Transactions on Pattern Analysis and Machine Intelligence"
arxiv: "2203.00555"
doi: 10.1109/TPAMI.2024.3386927
summary: Introduces DeepNorm, a residual normalization that scales the residual input before a layer normalization and downscales the branch weights at initialization, and uses it to train transformer translation models up to 1,000 layers.
review: draft
---

## What it shows

- It defines DeepNorm, a normalization function that modifies the residual connection of the transformer: each sublayer takes the input of the layer scaled by a constant, adds the branch output to it and applies a layer normalization to the sum, and the weights of the feed-forward networks, of the value projection and of the output projection of the attention are downscaled by a second constant at initialization (Section 4.1, Section 2).
- It gives the two constants for the three architectures from an analysis of the model update under stochastic gradient descent, with the goal that the model's output changes by an amount of the same order as the step size per step: on the encoder and on the decoder of an encoder-decoder model, and on an encoder-only or decoder-only model, in each case as a function of the numbers of layers on the two sides (Section 4.3, Figure 2, Appendices B and C).
- It proves that under these constants the magnitude of the model update is bounded by a constant times the changes of the sublayers' parameters, while vanilla post-normalization with standard initialization accumulates the update of every sublayer, which the paper identifies as the cause of the instability of deep transformers (Theorem 4.2, Theorem 4.3, Section 3, Section 4.2).
- It trains post-normalization, pre-normalization and initialization-based baselines and DeepNet on IWSLT-14 De-En and WMT-17 En-De, reporting that the post-normalization baselines diverge from 50L-50L while DeepNet trains stably up to 100L-100L, reaching 28.9 BLEU on WMT-17 En-De (Section 5, Table 1).
- It scales DeepNet to 1,000 layers on multilingual translation: a 200-layer 3.2B-parameter model outperforms the 48-layer 12B-parameter M2M-100 by about 5 BLEU points averaged over 7,482 translation directions of the Flores-101 subsets (Section 6, Table 3), and on OPUS-100 a 1,000-layer 3.8B-parameter model improves on a 48-layer 254M-parameter baseline by 4.4 BLEU (Section 6, Table 2).

## Limits

- The bound on the model update is derived under simplifying assumptions: the hidden dimension is set to $1$, the variance of the sum of the residual and the branch output is taken to be the sum of the two variances, and the branch weights are reduced to scalars of magnitude below one; the analysis is for stochastic gradient descent, which the paper only verifies empirically for Adam (Section 4.3, Appendix A.2).
- The experiments are machine translation only; the paper says extending DeepNorm to other tasks, such as language-model pretraining, is future work (Section 7).
- The paper first appeared as an arXiv preprint marked "Work in progress" (March 2022) and was published in IEEE Transactions on Pattern Analysis and Machine Intelligence 46(10):6761-6774 in October 2024; the wiki quotes the text of the arXiv version. Its scaling claim is one of depth, at the widths and sizes of its experiments.
