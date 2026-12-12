---
type: paper
title: "Critical Batch Size Revisited: A Simple Empirical Approach to Large-Batch Language Model Training"
authors:
  - William Merrill
  - Shane Arora
  - Dirk Groeneveld
  - Hannaneh Hajishirzi
year: 2025
venue: "The Thirty-ninth Annual Conference on Neural Information Processing Systems (NeurIPS) 2025"
arxiv: "2505.23971"
summary: "Measures the critical batch size of language model pre-training directly by branched training from checkpoints, and on OLMo 1B and 7B finds the gradient noise scale underestimates it and batch size warmup saves steps."
review: draft
---

> [!notation]
> - $\Delta$ — the token budget of one branched training run of the source, set to 2B tokens; the window in which a changed batch size has to recover its loss.
> - $\varepsilon$ — the loss tolerance of the source's measurement, set to 0.01: a branch whose loss recovers to within it of the small-batch loss counts as undegraded.

## What it shows

- The critical batch size can be measured directly without a proxy: from a checkpoint, train branches at several batch sizes for a fixed token budget $\Delta = 2$B tokens and take the largest batch size whose loss recovers to within a tolerance $\varepsilon = 0.01$ of the small-batch loss (Section 3.1). Applied at checkpoints of OLMo 1B and 7B pre-training, it gives the critical batch size as a function of training progress (Section 3.3, Figure 2).
- On both model sizes the critical batch size starts near 0 at initialization, grows rapidly within the first 50k tokens, and then plateaus around 4096 documents of 4096 tokens each, with a similar curve at 1B and 7B (Section 3.3, Figure 2).
- The gradient noise scale of [[mccandlish2018empirical]], computed with its estimator at the same checkpoints, underestimates the measured critical batch size by several orders of magnitude on both models, and its qualitative trend does not match the measured one, especially for OLMo 7B, whose mismatch is sharper than for OLMo 1B, whose qualitative pattern is more similar (Section 3.3, Figure 3).
- Batch size warmup — starting at a small batch and doubling it whenever the measured critical batch size has doubled — trains OLMo 1B to a slightly better loss than a small-batch control with 43% fewer gradient steps, while a fixed large batch that exceeds the early critical batch size saves 75% of the steps and reaches a lower pre-training loss but a worse loss after mid-training and on the downstream tasks (Section 4, Tables 1 and 2).

## Limits

- The measurement assumes that if a branch recovers in loss within $\Delta$ tokens its loss keeps matching the small-batch loss afterwards (the local recovery assumption, Section 3.1); the tolerance $\varepsilon = 0.01$ and the window $\Delta$ are set heuristically.
- The experiments are on two open-weight models of one family (OLMo 1B and 7B) with one pretraining corpus; the critical batch size is measured in documents of 4096 tokens, and the paper does not vary the sequence length or the corpus.
- Batch size warmup is validated on a single 1B-parameter run against two controls; the paper notes the warmup thresholds came from preliminary measurements and that the runs were not restarted after the measurements changed (Section 4.2).
- The critique of the gradient noise scale is empirical: the paper shows the proxy and the measurement disagree on these models, and does not prove the proxy wrong in general (Section 2 lists the assumptions it finds strong: SGD rather than Adam, and a well-conditioned Hessian).