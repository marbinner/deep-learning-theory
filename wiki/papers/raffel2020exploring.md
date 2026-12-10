---
type: paper
title: "Exploring the Limits of Transfer Learning with a Unified Text-to-Text Transformer"
authors: [Colin Raffel, Noam Shazeer, Adam Roberts, Katherine Lee, Sharan Narang, Michael Matena, Yanqi Zhou, Wei Li, Peter J. Liu]
year: 2020
venue: "Journal of Machine Learning Research 21(140), 1–67"
arxiv: "1910.10683"
summary: Unifies text tasks as text-to-text training with the T5 model, and reports that pre-training uses an inverse-square-root learning rate schedule with 10,000 warmup steps and that fine-tuning uses a constant small learning rate.
review: draft
---

## What it shows

- Every text task is cast as a text-to-text problem, in which both the input and the output are text strings, and a single model, T5, an encoder–decoder transformer, is pretrained on a mixture of these tasks and fine-tuned on each; it reports state-of-the-art performance on 18 of the 24 tasks it considers (Section 3.7, Table 14).
- Pre-training uses an "inverse square root" learning rate schedule $1/\sqrt{\max(n,k)}$, where $n$ is the current training iteration and $k$ the number of warm-up steps, set to $10^{4}$ in all experiments: a constant learning rate of 0.01 for the first $10^{4}$ steps, then the rate decays — the paper says it "exponentially decays" — until pre-training is over (Section 3.1.2, "Training").
- A triangular learning rate schedule produced slightly better results but requires knowing the total number of training steps ahead of time, so the more generic inverse square root schedule was used (Section 3.1.2).
- Fine-tuning uses a constant learning rate of 0.001, without warmup or decay (Section 3.1.2).

## Limits

The schedule is reported as a choice that worked, not as a result with a comparison of alternatives: the paper does not test what happens without warmup, and the triangular schedule's advantage is "slightly better" on their tasks. The claim that text-to-text unification does not hurt performance is measured on the benchmarks the paper lists. The learning rates and the warmup length are tied to the model sizes, batch size and the C4 corpus of the paper.