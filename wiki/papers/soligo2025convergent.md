---
type: paper
title: "Convergent Linear Representations of Emergent Misalignment"
authors: [Anna Soligo, Edward Turner, Senthooran Rajamanoharan, Neel Nanda]
year: 2025
venue: "arXiv preprint arXiv:2506.11618"
arxiv: "2506.11618"
summary: Studies a 9-adapter model organism of emergent misalignment on Qwen2.5-14B-Instruct, extracts a misalignment direction that steers and ablates misaligned behaviour, and finds adapters split between general and domain-specific misalignment.
review: draft
---

## What it shows

- Trains a minimal model organism of emergent misalignment: 9 rank-1 LoRA adapters on the MLP down-projections of central layers of Qwen2.5-14B-Instruct, fine-tuned on a bad-medical-advice dataset, which induces 11.3% misalignment with over 99% coherence (Section 2).
- Extracts a "misalignment direction" as the difference in mean residual-stream activations between aligned (alignment score above 70) and misaligned (below 30) responses of the fine-tuned model, and steers the aligned Qwen-14B with it: up to 50% misaligned responses in central layers, four times the rate of the fine-tune the vector was extracted from (Sections 3.1 and 3.2).
- Shows that ablating the direction removes misalignment: layer-wise ablation reduces misalignment from 11.25% to 0%, single-direction ablation from layer 24 reduces it to 1%, and transfer ablation of the direction extracted from the 9-adapter model reduces misalignment of other emergently misaligned models by 90% and 78%, while ablating a random vector of the same norm makes misalignment fluctuate in either direction by at most 10% (Section 3.4).
- Finds that different emergently misaligned fine-tunes converge to similar representations: the mean-diff directions of the 9-adapter medical model, the all-adapter medical model and the all-adapter sport model have pairwise cosine similarities above 0.8 in all but 4 layers (Section 3.5).
- Interprets the rank-1 adapters with logistic regression on their scalars: six of the nine adapters contribute to general misalignment and two specialize in misalignment in the fine-tuning domain (medical), and steering the two groups separately produces general or medical misalignment accordingly (Sections 4.1 to 4.3).

## Limits

- The efficacy of a single direction does not preclude a more complex, multi-dimensional representation of misalignment; the paper finds evidence of higher complexity that it does not yet characterize (Section 3.5).
- The cosine similarity between the $B$ vector of the single rank-1 adapter and the mean-diff direction is only 0.04, and the paper offers two explanations for why ablation nonetheless works, finding some evidence for both (Section 3.5).
- The steering and ablation experiments are on Qwen2.5-14B-Instruct model organisms, not on larger or frontier models.