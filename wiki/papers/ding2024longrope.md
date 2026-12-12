---
type: paper
title: "LongRoPE: Extending LLM Context Window Beyond 2 Million Tokens"
authors: [Yiran Ding, Li Lyna Zhang, Chengruidong Zhang, Yuanyuan Xu, Ning Shang, Jiahang Xu, Fan Yang, Mao Yang]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:11091-11104"
arxiv: "2402.13753"
summary: Introduces LongRoPE, which extends a rotary model's context window to 2048k tokens by searching one rescale factor per rotary dimension and a threshold on the token positions, with 1k fine-tuning steps.
review: draft
---

## What it shows

- Introduces LongRoPE, a positional-interpolation method that extends the context window of a pre-trained rotary-embedding language model to 2048k tokens with up to 1k fine-tuning steps at training lengths within 256k, while keeping the performance of the original short window (Abstract).
- Identifies two non-uniformities of positional interpolation by an empirical study on LLaMA2-7B (Section 2.2, Findings 1 and 2): the optimal rescale factor differs from rotary dimension to rotary dimension, and the initial positions of the sequence do better with less interpolation than the later ones.
- Formulates the extension as the search problem of Eq. (3) over a set of rescale factors, one per rotary dimension and one threshold on the token positions: the first threshold-many positions keep the original rotary angle and every later position multiplies the angle of dimension `i` by `\hat{\lambda}_{i}`, the reciprocal of the factor `\lambda_{i}` the search ranges over (Section 3.1).
- Solves it with an evolutionary search over the factors, each ranging over `[1.0, s × 1.25]` in steps of 0.01 with `s` the target extension ratio and the position threshold over `{0, 1, 2, 4, ..., 256}` (Table 4), seeded with the factors of position interpolation, NTK-aware scaling and YaRN, and constrained to be non-decreasing in the dimension (Section 3.2, Algorithm 1).
- Reports that the searched factors extend LLaMA2's context window from 4k to 32k tokens without fine-tuning, while position interpolation and the non-uniform NTK and YaRN rules make the perplexity spike after a 2x extension (Section 3.2, Figure 3).
- Introduces a progressive extension strategy: a first search at targets of 128k and 256k tokens, 400 fine-tuning steps at the 128k factors and 600 further steps at the 256k factors, then a second search on the fine-tuned model that reaches 2048k tokens without further fine-tuning, the final extension ratio being 512x (Section 3.3).
- Reports Books3 perplexity of the fine-tuned models from 8k to 2048k tokens, comparable or superior to the baselines within 8k-128k (Section 4.2, Table 6), and passkey-retrieval accuracy of at least 90% from 4k to 2048k for the LLaMA2 model fine-tuned at 256k (Section 4.2, Figure 4).
- Introduces a readjustment of the factors at short context lengths (4k and 8k), searched with a reduced upper bound, that mitigates the performance drop within the original context window; the ablation of Table 10 reports lower Proof-pile perplexity at 4k and 8k and a higher average benchmark accuracy with it (Section 3.3, Section 4.3, Table 10).
- Ablates the two non-uniformities: the dimension-wise factor carries most of the gain at 16k and 32k extensions, the initial-position threshold helps at those lengths but does not show the same impact at 2048k (Section 4.3, Table 11).

## Limits

- The method is demonstrated on LLaMA2-7B and Mistral-7B only; the paper states that it applies to any language model based on the rotary embedding but reports no other model (Section 4.1).
- The searched factors are not stated in the paper for any model; no table of it gives them. It announces that code and the LongRoPE-2048k models will be released (Abstract; Section 1), so the paper gives the rule and the search, not a set of numbers.
- The gain of the initial-position non-uniformity is reported at 16k and 32k extensions but not at 2048k, and the paper says it does not show the same impact there and that preserving only the initial tokens becomes non-useful, leaving it as future work (Section 4.3, Table 11).
- The perplexity numbers beyond 512k are measured with a sliding window of 256k and on 20 randomly selected Books3 books (Section 4.2).
