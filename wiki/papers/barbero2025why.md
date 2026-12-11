---
type: paper
title: "Why do LLMs attend to the first token?"
authors: [Federico Barbero, Álvaro Arroyo, Xiangming Gu, Christos Perivolaropoulos, Michael Bronstein, Petar Veličković, Razvan Pascanu]
year: 2025
venue: COLM 2025
arxiv: "2504.02732"
url: "https://openreview.net/forum?id=tu4dFUsW5z"
summary: Argues that attention sinks are a way for deep decoder-only transformers to avoid over-mixing, proves over-squashing bounds for multi-head attention, and measures them on LLaMa 3.1 and models pre-trained at different context lengths.
review: draft
---

## What it shows

- Argues, theoretically and empirically, that the sink pattern lets a decoder-only transformer avoid over-mixing: the norm of the Jacobian of the representation of one token with respect to the representation at an earlier layer of another token measures how far a perturbation spreads, and directing attention onto a sink token keeps that norm small.
- Shows rank collapse is a stronger condition than representational collapse: if the matrix of value vectors is within half a threshold of its mean matrix (Frobenius), then the last two token representations are within the threshold (Proposition 3.1, with the proof in Appendix D); the converse does not hold.
- Proves over-squashing bounds for multi-head attention (Theorem 3.2): the norm of the Jacobian between two tokens is bounded by a constant raised to the depth times the sum over causal paths from one token to the other of products of the total attention of each step along the path — the attention of every head of the layer added, plus a diagonal term — assuming the queries and keys are independent of the values and matrix norms that are sub-multiplicative. The paper reads the bound as showing how the sensitivity is controlled by the depth, the number of heads and the context length, and predicts stronger sinks in larger models and in models trained on longer contexts.
- Validates on Gemma 7B by perturbation: changing one word of a prompt spreads much further through the layers when the first token is removed (Figure 2), and the attention maps become smoother without it (Figure 3); removing the first token at inference also drops benchmark accuracy, to 0.00 on the 4096-context RULER task against 82.57 with it (Table 3).
- Pre-trains 120M-parameter LLaMa2-style models of [[gu2025when]]'s setup at different context lengths and finds sinks nearly absent at context 128 and much stronger at longer contexts, developing during training at a rate that grows with the context length, at comparable validation losses (Figures 5 and 7).
- Measures the sink rate over the LLaMa 3.1 family on 170 prompts and reports 45.97%, 73.49% and 78.29% of heads with a strong sink (attention above 0.8 on average over the first 64 tokens) for the 8B, 70B and 405B models (Table 1), with middle layers most active.
- Shows the sink follows the packing strategy: with $\langle\text{bos}\rangle$ fixed at the first position in pre-training, removing it at inference removes the sink (0.05% sink rate) and collapses the validation loss from 2.69 to 7.56; without $\langle\text{bos}\rangle$ in pre-training the sink forms at the first token anyway, slightly weaker (Table 2).
- Finds in a Gemma 7B head that attends to apostrophes two operating modes — a sharp activation when the condition holds, and attention onto the first token otherwise — with the smallest value norm on the first token, an "approximate no-op" head.

## Limits

The over-mixing account is supported by the bounds and the perturbation and pre-training experiments, but the bounds are upper bounds on a sensitivity that assumes queries and keys independent of the values, and the paper says its experiments are "a way to estimate" the Jacobian norm rather than measure it. The prediction that bigger models and longer contexts give stronger sinks is tested on one family (LLaMa 3.1, same training pipeline) and on 120M-parameter models; the sink metric follows [[gu2025when]]. The paper does not say why the sink forms at the first token; its account is that any token at the first position will do, since the sink's job is to prevent mixing of the tokens after it. It concedes that the mechanisms it describes will eventually disperse with increasing context length (footnote on Veličković et al.'s result).
