---
type: paper
title: "Scan and Snap: Understanding Training Dynamics and Token Composition in 1-layer Transformer"
authors: [Yuandong Tian, Yiping Wang, Beidi Chen, Simon Du]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.16380"
summary: Proves for a one-layer transformer trained by stochastic gradient descent on next-token prediction that attention first scans its context and then snaps to distinct tokens, dropping common ones.
review: draft
---

## What it shows

- Sets up next-token prediction with a one-layer transformer of one softmax self-attention layer and one decoder layer, with no positional encoding, long input sequences and a decoder that learns much faster than the attention layer (Assumption 1).
- Reparameterizes the model by two token-pair matrices, one of decoder logits and one of attention logits, and derives their gradient dynamics at batch size one (Lemma 1).
- Proves a **discriminative bias**: a distinct context token, one that occurs only with a single next token, gains attention logit, and a single common token loses it when at least one class that shares the query token has a distinct token (Theorem 2).
- Proves that among distinct tokens the relative gain of the leading token is its initial relative gain times an increasing growth factor, so the order in which tokens lose attention follows their co-occurrence with the query (Theorem 3), and that the growth passes a phase transition after which it is only logarithmic, so the attention pattern freezes (Theorem 4).
- Reports that the learning rates of the two layers control the final sparsity: a larger attention learning rate gives sparser attention, and a larger decoder learning rate gives faster convergence but a denser pattern (Section 6 and Figure 4).
- Verifies the dynamics on synthetic sequence-class data and on WikiText, where the first-layer attention becomes sparse and then freezes (Section 8 and Figures 4 to 7).

## Limits

- The theory is for one layer, one head, no positional encoding, an infinite sequence length, a decoder that learns much faster than the attention layer and weak correlations between the class distributions (Assumption 2); it does not cover stacked attention layers, multiple heads or positional encodings, which the paper discusses only as extensions.
- The analysis is of batch-size-one gradient dynamics in the two reparameterized logit matrices; the experiments use SGD with momentum and also Adam, for which the paper says it leaves the analysis for future work.
- The phase-transition theorem is derived under an approximation with a single common token and a single shared query token, with normalized quantities treated as constant (Section 6).
- The experiments are small: a synthetic vocabulary of 30 tokens with 2 sequence classes, and WikiText with one- and three-layer transformers.