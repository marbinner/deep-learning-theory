---
type: paper
title: "What Algorithms can Transformers Learn? A Study in Length Generalization"
authors: [Hattie Zhou, Arwen Bradley, Etai Littwin, Noam Razin, Omid Saremi, Josh Susskind, Samy Bengio, Preetum Nakkiran]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.16028"
summary: Proposes that a decoder-only transformer length-generalizes on an algorithmic task when the task has a short program in the RASP-L language, and reports experiments on tasks that do and do not.
review: draft
---

## What it shows

- States the RASP generalization conjecture: a decoder-only autoregressive transformer trained to completion on an algorithmic task is likely to length-generalize if the true next-token function can be represented by one causal transformer for all input lengths, that representation is simple enough to be written in RASP-L, and the training data is diverse enough that no shorter RASP-L program agrees with the task in distribution but not out of distribution (Section 2).
- Reports that tasks with a short RASP-L program length-generalize from training to test sequences ten tokens longer: count and mode reach 100% exact match, unique-token copy and sort 96%; tasks without one do not: copy with repeating tokens, addition and parity reach 0%, and the hard version of mode, listed with the tasks that do not length-generalize in Figure 1's table, reaches 0% (Section 4, Figure 1).
- Reports that changing the input and scratchpad format so that addition and parity have short RASP-L programs makes them length-generalize, reaching 100% exact match on the modified tasks (Sections 5.1 and 5.2, Figure 1).
- Reports that increasing the diversity of the training data, by sampling the length of the carry chain uniformly instead of sampling the two summands independently, makes forward addition length-generalize, and that a scratchpad enables length generalization on parity but hurts it on mode (Sections 5.1 and 5.2).
- Shows a setting where the min-degree-interpolator model of Abbe et al. (2023) predicts the wrong out-of-distribution behaviour for transformers while the RASP-based conjecture predicts it (Section 6).

## Limits

The RASP generalization conjecture is stated as a conjecture, not proved; the paper calls it phenomenological rather than mechanistic and says it does not claim that trained weights are close to the compiled RASP-L program. The experiments train decoder-only transformers with learned positional embeddings from scratch on synthetic algorithmic tasks, and the paper does not expect or observe perfect length generalization over arbitrary lengths. Task diversity is varied only through the range of lengths seen in training. The theoretical comparison is one example against one alternative model of learning.
