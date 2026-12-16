---
type: paper
title: "The Curious Case of Neural Text Degeneration"
authors: [Ari Holtzman, Jan Buys, Li Du, Maxwell Forbes, Yejin Choi]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1904.09751"
summary: "Shows that maximization-based decoding of a language model produces repetitive degenerate text, that pure sampling suffers from an unreliable tail, and that nucleus sampling of the top probability mass gives text closer to human writing."
review: draft
---

## What it shows

- Even though likelihood training gives high-quality language models, maximization-based decoding such as greedy and beam search leads to degeneration: text that is bland, incoherent or stuck in repetitive loops (Abstract; Sections 4.2 and 4.3).
- Pure sampling from the full distribution gives incoherent text and higher perplexity than human text, which the paper attributes to an unreliable tail of many low-probability candidate tokens (Section 1; Section 4.2, Table 1).
- The probability the model assigns to a repeated phrase increases with each repetition, creating a positive feedback loop for most phrases tested (Figure 4).
- The paper proposes nucleus sampling, which truncates the distribution to the smallest set of tokens with cumulative probability above a threshold p and samples from it; it reports the closest perplexity to human text, the highest HUSE score and low repetition among the compared decoding methods (Section 3.1, Table 1, Section 6.1).

## Limits

- The main comparison uses one model, GPT-2 Large with 762 million parameters, and held-out WebText; the paper reports its analyses mostly for that model and corpus (Section 4.1).
- The explanation that human language does not maximize probability is a conjecture attributed to Gricean communication, not a theorem (Section 4.3).
- The paper evaluates a finite set of decoding methods and hyperparameters; its conclusion that nucleus sampling is the best available strategy is empirical and tied to its evaluation metrics.
