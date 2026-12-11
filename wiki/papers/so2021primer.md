---
type: paper
title: "Primer: Searching for Efficient Transformers for Language Modeling"
authors: [David R. So, Wojciech Mańke, Hanxiao Liu, Zihang Dai, Noam Shazeer, Quoc V. Le]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021), pp. 6010-6022"
arxiv: "2109.08668"
summary: Searches at the level of TensorFlow primitives for a cheaper Transformer and finds Primer, whose gains come mostly from squaring the feed-forward ReLU activations and adding a depthwise convolution after each Q, K and V projection.
review: draft
---

## What it shows

- Introduces Primer, a Transformer found by searching over the TensorFlow primitives of the model, which reaches the quality of the original Transformer with less than half the training compute on the LM1B search task (Sections 1 and 3), and reduces the training cost on C4 at 500M parameters by 4-fold (Abstract).
- Attributes most of its gain to two modifications: squaring the ReLU activations of the feed-forward block, and adding a depthwise convolution after each Q, K and V projection of self-attention; a Transformer with only these two is called Primer-EZ (Sections 1 and 3).
- Reports that the squared-ReLU modification is the most effective of the modifications it finds, that rectified polynomial activations of higher degree had been studied before but not shown useful in Transformers, that squared ReLU has asymptotics at infinity different from ReLU, GELU and Swish, and that it is equivalent to a ReGLU variant when that variant's two weight matrices are equal and squared ReLU follows a linear map with the same weight (Section 3, Figures 5 and 6).
- Reports that Primer transfers to other codebases, datasets and model families: on T5 at the full T5 compute scale it reduces the training cost on C4 4-fold (Section 4.3 gives 4.2X at 537M parameters, and the Abstract says 4X at 500M parameters), the Primer-EZ modifications reduce the compute of Switch Transformer by 1.5X, and squared ReLU alone reduces the training cost of Synthesizer by 2.0X (Sections 1 and 4).
- Reports that the gains grow with compute and follow a power law in quality at optimal model sizes, and that a 1.9B-parameter Primer reaches the one-shot performance of the Transformer with a third of the training compute (Abstract and Section 4).

## Limits

- The comparisons are of training cost at fixed quality on auto-regressive language modeling and on the one-shot tasks of the paper; the paper studies the squared ReLU activation in isolation from the depthwise convolution on Synthesizer (Section 4.2) and in the insertion study of Appendix A.7, where each modification is added in isolation to a vanilla Transformer; elsewhere the two modifications come together in Primer and Primer-EZ.
- The relation between squared ReLU and the GLU variants is stated as an equivalence under a specific condition and as a belief that squared ReLU captures the benefits of the GLU variants; the evidence for the belief is the paper's own experiments (Section 3).