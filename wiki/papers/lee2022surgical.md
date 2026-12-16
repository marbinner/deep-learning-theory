---
type: paper
title: "Surgical Fine-Tuning Improves Adaptation to Distribution Shifts"
authors: [Yoonho Lee, Annie S. Chen, Fahim Tajwar, Ananya Kumar, Huaxiu Yao, Percy Liang, Chelsea Finn]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2210.11466"
summary: Shows that fine-tuning only a chosen subset of layers can beat full fine-tuning under distribution shift, and that the best layers depend on the type of shift.
review: draft
---

## What it shows

- Defines surgical fine-tuning as minimizing the target loss over a chosen subset of layers while freezing the rest (Section 2, Eq. (1)).
- Reports supervised fine-tuning experiments on nine distribution shifts, showing that fine-tuning one block beats full fine-tuning on every domain; input-level shifts favor early blocks, feature-level shifts a middle block, and output-level shifts the last layers (Section 2.1, Figures 2 and 4, Table 1).
- Proves for two-layer ReLU networks with squared loss that under an invertible input perturbation with unchanged labels, first-layer tuning can reach zero target loss while last-layer tuning can fail; under a label-scaling perturbation, the reverse holds (Section 3.1, Propositions 1 and 2).
- Proves for two-layer linear networks that with finite target data there are source and target distributions for which first-layer tuning reaches zero target loss while full fine-tuning has positive loss at all times under gradient flow (Section 3.2, Theorem 1).
- Studies automatic layer selection by relative gradient norm (Auto-RGN), gradient signal-to-noise ratio (Auto-SNR) and cross-validation; reports that cross-validation performs best, and that Auto-RGN is the best method requiring a single fine-tuning run (Section 4.2, Table 4).

## Limits

The theoretical results are for two-layer networks: the expressivity propositions use ReLU activations and existence constructions, and the comparison with full fine-tuning uses linear activations, squared loss and gradient flow on a specific family of distributions and small target samples. The experiments compare contiguous blocks or all layers, not arbitrary subsets under a fixed parameter budget, and the paper does not give a general criterion proved to select the optimal layers for every distribution shift.
