---
type: paper
title: "Is your batch size the problem? Revisiting the Adam-SGD gap in language modeling"
authors: [Teodora Srećković, Jonas Geiping, Antonio Orvieto]
year: 2026
venue: "Transactions on Machine Learning Research (TMLR), December 2026, https://openreview.net/forum?id=1spcnOJogl; the arXiv version is 2025"
arxiv: "2506.12543"
summary: Trains more than 250 fully trained transformer language models over more than a thousand training runs, and reports that the gap between Adam and SGD depends strongly on the batch size.
review: draft
---

## What it shows

- With a fixed token budget and the learning rate and momentum tuned for each method, SGD with momentum is close to Adam at batch size 1 and far behind it at batch size 1024: over three seeds the mean validation perplexity gap falls from 102.280 at batch size 1024 to 2.184 at batch size 1, on a 160M-parameter transformer trained on 3.2B SlimPajama tokens (Section 2.2, Table 1, Figure 1).
- SignSGD with momentum, and Adam with its two decay rates set equal, keep most of their performance at large batch sizes, where SGD with momentum does not (Section 2.2, Figure 1).
- On FineWeb, after 13B tokens with a constant learning rate and tuned learning rate and momentum, SignSGD with momentum performs well at batch sizes 16 and 512, while SGD with momentum at the large batch lags by about 4B tokens and the gap does not shrink as training proceeds (Section 2.5, Figure 6).
- Without momentum, warming up or clipping, increasing the batch size from 16 to 512 leaves the per-step progress of SGD largely unchanged while SignSGD improves substantially (Section 2.6, Figure 7).
- The paper revisits heavy-tailed class imbalance, directional sharpness and Hessian heterogeneity in its own setting and reports that each describes aspects of the failure of large-batch SGD but does not account for the dependence on the batch size (Section 3).
- It attributes the difference to the mean update: the mean update of unclipped SGD does not depend on the batch size at fixed parameters and learning rate, while that of signed methods does, through the signal-to-noise ratio; it supports this with a stochastic differential equation approximation and finite-time bounds (Section 5, Theorem 1, Propositions 1 to 3).

## Limits

- The runs are at academic scale, up to 1B parameters, and at fixed token budgets; the paper says that small batches are impractical at large scale and that its aim is to probe the theory, not to recommend settings (Sections 1 and 6).
- The optimizer gap it measures is in validation perplexity of language models; the paper does not claim that its mechanism accounts for the gap in vision transformers or in other architectures.
- Its theory is for signed methods without momentum and under assumptions on the objective and the noise; it does not prove a rate for Adam.
- The paper states that its measurements of directional sharpness and gradient correlation diagnose SGD's success or failure but do not by themselves explain why the diagnosis changes with the batch size (Section 3.2).