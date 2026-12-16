---
type: paper
title: "Revisiting Continual Learning in Language Models: A Three-Interface Diagnosis of Stability and Plasticity"
authors: ["Keuntae Kim", "Beomseok Lee", "Hyunwoo Kim", "Yong Suk Choi"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2611.30151"
summary: Evaluates incremental learning of language models through a trained head, a fresh probe and a classifier-free backbone diagnostic, and tests head-only re-alignment of the language-model head.
review: draft
---

## What it shows

- **Three interfaces disagree.** In class-incremental experiments with encoder and decoder language backbones, the trained head indicates severe forgetting, a newly trained linear probe indicates near-complete recoverability, and a classifier-free backbone diagnostic indicates partial representation drift (Section 5.1, Finding 1).
- **Backbone diagnostic is consistent.** Across ten backbones, five clustering algorithms and three metrics, BWT and FWT at the backbone are negatively related (mean correlation $-0.74$, negative in all 150 configurations), and clustering-free diagnostics are also negative (Section 5.2, Finding 2).
- **Head-only re-alignment recovers much of the gap.** Freezing an incrementally trained backbone and re-optimizing only the language-model head recovers 96–99% of the gap to joint training for replay- and distillation-based methods, and 74.6% for plain sequential fine-tuning (Base), with the residual concentrated on FewRel for Base (Section 6, Finding 4, Table 3).
- **Deployable post-hoc variant.** Re-aligning the head once per checkpoint with a replay buffer of roughly one example per class on Llama-3.2-1B raises average standard accuracy from 35.92 to 59.72 and backward transfer from minus 69.74 to minus 17.10 over four dataset–method pairs, without accessing the full training split of the evaluated task (Appendix F.2, Table 19).

## Limits

- Task-adaptive JLT is an oracle-style diagnostic that adapts the head on the training split of each task before evaluating it, so its gains are not standard class-incremental performance (Section 6, Threats to interpretation; Limitations).
- The backbone diagnostic is a classifier-free separability proxy rather than task accuracy, and the configurations over clustering choices are related rather than independent samples (Limitations).
- Experiments cover models below 10B parameters; larger models and some methods could not be run within the compute budget (Limitations).
