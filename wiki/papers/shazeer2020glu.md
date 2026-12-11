---
type: paper
title: "GLU Variants Improve Transformer"
authors: [Noam Shazeer]
year: 2020
venue: "arXiv preprint"
arxiv: "2002.05202"
summary: Defines the gated linear unit variants ReGLU, GEGLU and SwiGLU, and reports that the GEGLU and SwiGLU feed-forward layers reach the best held-out perplexities of the layers compared on the T5 pre-training task.
review: draft
---

## What it shows

- Defines variants of the [[GLU]], each the component-wise product of two linear projections of the input, one of them passed through a different nonlinearity in place of the sigmoid: the ReGLU with the rectifier, the GEGLU with the GELU, and the [[SwiGLU]] with the Swish (Section 2, Eq. (5)).
- Places one of them in the feed-forward sublayer of the [[Transformers|transformer]] in place of the first linear transformation and the activation, with the biases omitted, so that the layer has three weight matrices rather than two; to keep the parameters and the computation constant it reduces the hidden width from 3072 to 2048 (Section 2, Eq. (6), Section 3.1).
- Reports held-out log-perplexity on the [[T5]] span-filling pre-training task for the variants matched in parameters and computation: at 524,288 steps the GEGLU reaches 1.633 and the SwiGLU 1.636, against 1.677 for the ReLU baseline and 1.679 for the GELU (Table 1). The GEGLU and SwiGLU variants produce the best perplexities (Section 3.2).
- Reports fine-tuning on a mixture of SQuAD, GLUE and SuperGLUE, where the GLU variants perform best on most of the tasks while the results are noisy (Section 3.3, Tables 2 to 4).

## Limits

The evidence is empirical, from one model size and one pre-training task of the T5 setup; the paper proves nothing about the variants, and its conclusion says that it offers no explanation as to why they seem to work. Each architecture is compared through one fully trained run, with four shorter runs of 65,536 steps per architecture to measure inter-run variability, and the paper says the fine-tuning results are noisy. The experiments are on the T5 encoder-decoder model and its span-filling objective alone.
