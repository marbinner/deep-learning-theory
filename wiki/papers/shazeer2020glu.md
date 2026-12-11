---
type: paper
title: "GLU Variants Improve Transformer"
authors: [Noam Shazeer]
year: 2020
venue: arXiv preprint
arxiv: "2002.05202"
summary: Introduces the gated-linear-unit variants ReGLU, GEGLU and SwiGLU for the feed-forward layer of the transformer and reports lower held-out perplexity than the ReLU and GELU baselines in a T5 pre-training setup.
review: draft
---

## What it shows

- Restates the gated linear unit as the component-wise product of two linear projections of the input, one of which is passed through the sigmoid, and defines variants that put the rectifier (ReGLU), the GELU (GEGLU) or the Swish (SwiGLU) in place of the sigmoid, and a bilinear layer with no activation (Section 2; [[ReGLU]]).
- Proposes to use these layers in place of the first linear transformation and the activation of the transformer feed-forward layer, omitting the biases and reducing the hidden size by a factor of $2/3$ so that the three-matrix layer has the number of parameters and the computation of the two-matrix layer it replaces (Section 2).
- Reports held-out log-perplexity on the T5 span-filling task after 524,288 pre-training steps of 1.645 for ReGLU, 1.633 for GEGLU, 1.636 for SwiGLU and 1.648 for the bilinear layer, against 1.677 for the ReLU baseline and 1.679 for the GELU baseline (Table 1, Section 3.2).
- Reports that the variants also perform best on most of the fine-tuning tasks of GLUE, SuperGLUE and SQuAD, while calling the results noisy (Section 3.3).

## Limits

The comparison is at the scale of the T5 base model: an encoder and a decoder of 12 layers each, a model width of 768, 12 attention heads and a feed-forward hidden size of 3072, reduced to 2048 for the three-matrix layers (Section 3.1). The pre-training result is reported at 524,288 steps, with four shorter runs of 65,536 steps to measure the variation between runs, and fine-tuning is one run per model on a mixture of tasks (Sections 3.2 and 3.3). The paper offers no explanation for the improvements (Section 4).
