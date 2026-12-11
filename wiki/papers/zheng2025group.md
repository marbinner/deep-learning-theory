---
type: paper
title: "Group Sequence Policy Optimization (GSPO)"
authors: ["Chujie Zheng", "Shixuan Liu", "Mingze Li", "Xiong-Hui Chen", "Bowen Yu", "Chang Gao", "Kai Dang", "Yuqiong Liu", "Rui Men", "An Yang", "Jingren Zhou", "Junyang Lin"]
year: 2025
venue: "arXiv preprint"
arxiv: "2507.18071"
summary: Introduces group sequence policy optimization, a policy-gradient algorithm for language models that uses a length-normalized importance ratio of whole responses, clipped at the sequence level, with group-standardized rewards as advantages.
review: draft
---

## What it shows

- **The GSPO objective** (Equations (5)–(7), Section 4.1): each query is answered by a group of responses sampled from the old policy; the advantage of a response is its reward standardized by the mean and standard deviation of the rewards in the group, and the response is weighted by the ratio of the likelihoods of the whole response under the current and the old policy, raised to the power of the inverse of its number of tokens and clipped to a range around one. Clipping therefore acts on entire responses, not on individual tokens.
- **A gradient comparison with GRPO** (Section 4.2, Equations (8)–(12)): the gradient of the GSPO objective weights every token in a response equally, by the sequence-level ratio, whereas GRPO weights each token by its own likelihood ratio.
- **A token-level variant, GSPO-token** (Section 4.3, Equations (13)–(17)): it multiplies a stop-gradient copy of the sequence ratio by a per-token likelihood ratio with a stop-gradient denominator, and is numerically identical to GSPO when all tokens of a response share one advantage.
- **Experiments** (Section 5.1): a cold-start model fine-tuned from Qwen3-30B-A3B-Base is trained with GSPO and with GRPO on AIME'24, LiveCodeBench and CodeForces; the source reports higher training efficiency and better benchmark performance for GSPO, and reports that GSPO converges without the Routing Replay strategy that GRPO needs for mixture-of-experts models (Section 5.3).

## Limits

- The comparison is one cold-start model of one mixture-of-experts family, on three benchmarks, with clipping ranges chosen for each algorithm; the paper states no theorem about the variance of either gradient.
- The argument that the token-level importance ratio is misapplied is the importance-sampling argument of Section 3; the model collapses that it predicts are reported as observations.
- The paper reports training curves in figures rather than in tables, and gives no numerical values for the final scores in the text.
