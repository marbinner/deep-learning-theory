---
type: paper
title: "Universal Transformers"
authors: ["Mostafa Dehghani", "Stephan Gouws", "Oriol Vinyals", "Jakob Uszkoreit", "Łukasz Kaiser"]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1807.03819"
summary: "A transformer whose layers are one block of weights applied a fixed or adaptive number of times, equivalent to a multi-layer transformer with tied parameters, and 0.9 BLEU over a transformer on WMT14."
review: draft
---

## What it shows

- Refines the representation of every position with the same self-attention and transition block, applied in parallel at every recurrent step and shared across positions and steps, and adds a per-position halting mechanism that decides how many steps a position takes (Section 2, Figure 1).
- States that run for a fixed number of steps the model is equivalent to a multi-layer transformer with tied parameters across all its layers, and that both the self-attention and the transition weights are tied across layers, so the model can also be read as a block of parallel recurrent networks, one per position (Section 4).
- Reports that with a fully-connected transition function and no halting the base model reaches 28.9 BLEU on WMT14 English-German, against 28.0 for the base transformer, with approximately the same number of parameters (Section 3.6, Table 7).
- Reports state-of-the-art results on the bAbI tasks and on LAMBADA, and outperforms the LSTM and the vanilla transformer by a wide margin on the three algorithmic tasks; on LAMBADA a fixed model used six steps while the halting model averaged 8.2 steps and two fixed models of eight and nine steps did not reach it, which the authors read as the halting acting as a regulariser (Section 3.1, Section 3.3, Section 3.4).
- Argues that sharing the weights across sequential steps is what lets the number of steps depend on the input, which is what makes the model computationally universal under a non-constant number of steps, where a standard transformer with constant depth is not (Appendix B).

## Limits

- The equivalence to a multi-layer transformer with tied parameters is a statement about the function the model computes at a fixed number of steps; the paper does not measure whether tying is what produces the accuracy gains it reports, and the gain over a transformer is 0.9 BLEU on machine translation, against a weighted transformer of the same size it is 0.5.
- The halting mechanism degraded results on machine translation, as the paper says, and its effect on the algorithmic tasks is read as a regulariser rather than measured as one.
- The universality claim assumes a non-constant number of steps, even if deterministic, and finite precision is what excludes the standard transformer; it says nothing about depth a trained model can realize in practice.
- The experiments are on LSTMs, transformers and this model on tasks of the papers' own benchmarks; nothing is measured about the input and output embeddings of the model, which the paper does not tie or untie.