---
type: paper
title: "Power Scheduler: A Batch Size and Token Number Agnostic Learning Rate Scheduler"
authors: [Yikang Shen, Matthew Stallone, Mayank Mishra, Gaoyuan Zhang, Shawn Tan, Aditya Prasad, Adriana Meza Soria, David D. Cox, Rameswar Panda]
year: 2024
venue: "arXiv preprint"
arxiv: "2408.13359"
summary: A learning-rate scheduler that sets the rate to a power law in the number of tokens trained so far, times the batch size, so that it needs no end time in advance; with maximal-update parametrization its hyperparameters transfer across runs.
review: draft
---

> [!notation]
> - $T$ — the number of training tokens of a run; the source writes it `T` for the total and `n` for the number trained so far.
> - $\beta$ — the batch size; the source writes it `β`.
> - $\gamma$ — the ratio of the optimal learning rate to the batch size; the source writes it `γ`.
> - $a$ — the amplitude of the scheduler's rate; the source writes it `a`.
> - $s$ — the power-law exponent of the scheduler's rate; the source writes it `b`.
> - $\eta_{\max}$ — the upper bound the scheduler puts on the learning rate; the source writes it `η_max`.

## What it shows

- Sweeping the optimal learning rate of the WSD scheduler over batch sizes and token counts on proxy models of 12M, 36M and 121M parameters, the ratio of the optimal rate to the batch size approximately follows a power law in the number of training tokens, $\gamma = 4.6\,T^{-0.51}$, the correlation the paper fits after aggregating the three sizes (Equation 5, Section 3.2).
- The Power scheduler sets the learning rate after warmup to $\min(\eta_{\max}, \beta\, a\, n^{s})$ with $n$ the number of tokens trained so far (Equation 7, Section 4); it needs no end time in advance, and can be combined with warmup and a decay phase as the WSD scheduler is (Equation 8).
- With $a = 4$, $s = -0.51$ and $\eta_{\max} = 0.02$, chosen from the hyperparameter searches of Section 4, the Power scheduler gives comparable or better perplexity and downstream accuracy than cosine and WSD on 1B dense and 1B mixture-of-experts models trained on 1T tokens (Section 5.1, Table 5); its 3B dense model, pretrained on 1.25T tokens, is comparable to state-of-the-art 2B to 4B models, and its 3B mixture-of-experts model, pretrained on 3T tokens, performs similarly to state-of-the-art 1B to 2B dense models (Section 5.2, Tables 6 and 7).

## Limits

The power-law relation between the optimal learning rate, the batch size and the number of training tokens is an empirical observation on proxy models trained on the RedPajama corpus, not a theorem (Section 3). The comparison with cosine and WSD is at 1B parameters; at 3B the paper compares its Power-trained models to other open-source language models, and those runs are pretrained with a two-stage schema whose second stage decays the rate exponentially. The scheduler is tuned with maximal-update parametrization; the proxy search runs on RedPajama (line 153 of the source, which scopes it to Sections 3 and 4), the 1B runs of Section 5.1 name no corpus, and the 3B runs use a different corpus in each of their two stages.
