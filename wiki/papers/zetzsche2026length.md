---
type: paper
title: "Length Generalization for Transformers via Compression"
authors: [Georg Zetzsche, Hongjian Jiang, Andy Yang, Pascal Bergsträßer, Marco Sälzer, David Chiang, Anthony W. Lin]
year: 2026
venue: arXiv preprint
arxiv: "2609.08851"
summary: Bounds the sample size needed for transformers to length-generalize on C-RASP and C-RASP+ tasks exponentially in the size of the smallest formula, through compression of words into power words.
review: draft
---

## What it shows

- Refines the length complexity of the finite-precision C-RASP fragments $\text{C-RASP}_{+}$ and $\text{C-RASP}_{1}$ with compressed strings, power words (run-length encodings), and proves that their compressed length complexity is polynomial (Theorem 2).
- Derives a sample size bound for length generalization that is exponential in the size of the smallest $\text{C-RASP}_{+}$/$\text{C-RASP}_{1}$ formula (Corollary 3; the improvement over the previously known doubly exponential bound is stated after Theorem 2).
- Applies the bound to separate tasks: $\text{COUNT}_{k}$ and $\text{MAJ}_{k}$ have specifications of size polynomial in $\log k$ and the paper expects them to length-generalize, which its new experiment on $\text{COUNT}_{k}$ and the cited literature support, while $\text{PARITY}_{k}$ is definable only by a formula of size polynomial in $k$, and the paper's experiments imply that exponentially many samples may be required, explaining the observed failure at moderate $k$ (Section 4).

## Limits

The bounds are for tasks definable in $\text{C-RASP}_{1}$ and $\text{C-RASP}_{+}$ and for an idealized learner; the source names the search for other fragments that admit reasonable sample bounds as future work. The compression is of training words into power words, not of the weights of a trained network: the page's subject, pruning of weights, is not studied in this paper.