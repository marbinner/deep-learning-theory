---
type: paper
title: "Context Poisoning as Extreme-Value Attention Interference in Long-Context Language Models"
authors: ["Meysam Ghaffari", "Nina Fatehi", "Bhaskar Sen", "Nasim Sabetpour", "Carlos Morato"]
year: 2026
venue: arXiv preprint
arxiv: "2609.22101"
summary: "In a Gaussian single-head abstraction of long-context retrieval, accuracy decays toward a chance floor as the distractor count grows, unless the signal margin grows like the square root of twice the log of that count."
review: draft
---

## What it shows

- In a diagnostic attention model, one decisive item with attention logit at most $\gamma$ and $N$ effective distractors with independent Gaussian logits of scale $\sigma$, with the decoder using the evidence when its attention mass is above a threshold, the expected accuracy is at most $a_{0}+(1-a_{0})\bigl[\Phi\bigl((\gamma+\tau\log\tfrac{1-\rho}{\rho})/\sigma\bigr)\bigr]^{N}$, so it tends to the base accuracy $a_{0}$ as $N\to\infty$ (Theorem 1).
- For the bound to permit accuracy near one, the decisive item's margin must grow like $\sigma\sqrt{2\log N}+O(1)$ in the number of effective distractors (Theorem 1).
- With a random relevant logit exceeding $\gamma$ with probability at most $\delta$, the same bound gains the additive term $\delta$ (Corollary 1).
- The paper measures the abstraction against real models: on a key–value retrieval task with $N=300$ records, accuracy near ceiling for unrelated and same-domain distractors falls in same-format and near-alias conditions across Claude Sonnet 4, GPT-4.1 and Gemma 3 (12B), and the Gaussianity tests on the attention logits reject normality at every context length, so the source treats the theorem as a diagnostic baseline rather than a calibrated quantitative bound (Appendices C and D).

> [!notation]
> - $\tau$ — the temperature of the attention softmax.
> - $\mathrm{S}_{\star}$ — the attention logit of the decisive item, almost surely at most $\gamma$.
> - $N$ — the number of effective distractors, the distractors whose scores have non-negligible upper-tail probability near the relevant score.
> - $\alpha_{\star,N}$ — the attention mass the decisive item receives.
> - $\gamma$ — the almost-sure upper bound on the decisive item's attention logit, the signal margin.
> - $\rho$ — the attention-mass threshold above which the decoder uses the evidence.
> - $a_{0}$ — the base accuracy: the accuracy without the decisive evidence.
> - $A_{N}$ — the expected accuracy at $N$ effective distractors.
> - $\Phi$ — the standard normal cumulative distribution function.
> - $\delta$ — the probability that the decisive item's attention logit exceeds $\gamma$.

## Limits

- The theorem's distractor logits are independent, identically distributed Gaussian noise; the paper's own diagnostics reject normality at every context length and reject exact Gumbel fit for Gemma 3, and reject independence of the logits at $N=100$, so the source treats the bound as a diagnostic baseline rather than a calibrated quantitative bound (Appendix D).
- The abstraction is a single retrieval bottleneck: many language-model computations are multi-layer and multi-head, and the theorem says nothing about how the decisive evidence is found or used beyond the $\rho$-faithfulness of the decoder (Section "A theorem for attention-mediated poisoning").
- The empirical studies measure the predictions on production models but are not a test of the theorem's Gaussian law; the confusability study's conditions are not points on a single monotonic similarity scale (Section "Empirical study: distractor confusability at fixed context length").