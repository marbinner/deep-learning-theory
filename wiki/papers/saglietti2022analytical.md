---
type: paper
title: "An Analytical Theory of Curriculum Learning in Teacher-Student Networks"
authors: ["Luca Saglietti", "Stefano Sarao Mannelli", "Andrew M. Saxe"]
year: 2022
venue: "Journal of Statistical Mechanics: Theory and Experiment, 2022(11):114014"
arxiv: "2106.08068"
doi: 10.1088/1742-5468/ac9b3c
summary: Solves a sparse teacher-student model of curriculum learning in the high-dimensional limit, finding a speed advantage online, little asymptotic benefit in batch learning, and a large benefit with a coupling between phases.
review: draft
---

## What it shows

- The model is a one-layer teacher and a one-layer student of the same size; the teacher is sparse, with only a fraction of its weights non-zero, and each input has relevant components of unit variance and irrelevant components whose variance sets the difficulty of the example (Section 2).
- In the online setting, with one pass over the data and the number of samples proportional to the input dimension, the paper derives learning trajectories in the high-dimensional limit and reports that curriculum learning is the best of curriculum, no curriculum and anti-curriculum when the parameters are optimized, but that the gain is mainly a speed-up with little effect on final accuracy (Section 3, Figures 1–2).
- The benefit needs a sparse teacher: the paper reports that non-sparse tasks do not benefit, and that the size of the gain depends on the sparsity and on the fraction of easy examples (Section 3 and the supplement).
- In batch learning, a convex teacher-student model has no memory of earlier phases: without a modification of the loss, the final minimum is determined by the last data slice, so a curriculum has no effect (Section 4).
- Adding an elastic coupling between successive phases, a Gaussian prior centred on the previous phase's solution, produces a measurable asymptotic advantage for curriculum learning in the batch setting (Section 4, Figures 4 and 5).
- The paper reports a CIFAR-10 experiment with a single-layer network and a distractor image whose contrast sets the difficulty, where the curriculum with an elastic penalty improves final accuracy (Section 5, Figure 7).

## Limits

The results are derived with the replica method and the high-dimensional limit, so they are analytical predictions rather than finite-size theorems. The online analysis assumes one pass over the data, and the batch analysis assumes a convex loss and exact minimisation within each phase. The paper reports simulations and a CIFAR-10 experiment, not a proof for deep networks. The arXiv comment says the paper was accepted at NeurIPS 2022, while the DOI record gives the Journal of Statistical Mechanics; the note follows the DOI record.
