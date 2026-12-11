---
type: paper
title: "GLU Variants Improve Transformer"
authors: [Noam Shazeer]
year: 2020
venue: arXiv preprint
arxiv: "2002.05202"
summary: "Tests variants of the gated linear unit in the feed-forward layers of a T5 transformer and reports lower held-out perplexity for several of them than for the ReLU or GELU feed-forward layer."
review: draft
---

## What it shows

- Recalls the gated linear unit, the component-wise product of two linear projections of the input one of which is sigmoid-activated, and defines its variants ReGLU, GEGLU and SwiGLU, which replace the sigmoid gate with the rectifier, the Gaussian error linear unit and the Swish function (Section 2, Eq. (5)).
- Proposes feed-forward layers built on them, with three weight matrices in place of two and the hidden width reduced by a factor of two thirds, so that the parameter and operation counts match those of the two-matrix layer (Section 2, Eq. (6)).
- Reports held-out log-perplexity on the T5 span-filling objective for the base-size model, with 12 encoder and 12 decoder layers, a model width of 768 and a feed-forward width of 3072 reduced to 2048 for the gated variants: GEGLU at 1.633 and SwiGLU at 1.636 after 524,288 steps are the lowest of the eight layers it compares, against 1.677 for the ReLU baseline and 1.679 for GELU (Section 3, Table 1).
- Reports fine-tuning on an examples-proportional mixture of SQuAD, GLUE and SuperGLUE and says the GLU variants perform best on most of the tasks, while calling the results noisy (Section 3.3, Tables 2, 3 and 4).
- Says that it offers no explanation of why these architectures seem to work (Section 4).

## Limits

The evidence is empirical and comes from one setup: a T5 base model pre-trained on C4 with a denoising span-filling objective, one fine-tuning run per model, and development-set scores. The perplexities are compared at equal parameter and operation counts, which the hidden width is reduced to keep, and four shorter runs of 65,536 steps per architecture measure the variability of the numbers. The paper gives no theoretical analysis of approximation, optimization or generalization for the variants, and it tests them only as the feed-forward layer of an encoder-decoder transformer.
