---
type: paper
title: "Investigating the Pre-Training Dynamics of In-Context Learning: Task Recognition vs. Task Learning"
authors: [Xiaolei Wang, Xinyu Tang, Wayne Xin Zhao, Ji-Rong Wen]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2406.14022"
summary: Measures task recognition and task learning across pretraining checkpoints of several language models and finds the two abilities change in opposite directions and their competition correlates negatively with final in-context performance.
review: draft
---

## What it shows

- Follows Pan et al. (2023) to measure task recognition (TR) with random labels and task learning (TL) with abstract labels across 16 classification datasets, on 16 intermediate checkpoints of eight language models including the Pythia suite, MiniCPM-2B, Amber-7B, OLMo-7B and CrystalCoder-7B (Section 3.1).
- Defines a competition indicator that fires when TR and TL accuracy change in opposite directions by more than 0.01, and a competition intensity as the ratio of the changes (Section 2.2, Eq. (3) and Eq. (4)).
- Reports that all eight models show competition during pretraining, for some more than half the time, and that average competition intensity across pretraining has a Pearson correlation of $-0.591$ with final in-context performance (Section 3.2, Figures 2 and 4).
- Reports that larger model size moves the onset of competition earlier but lowers its average intensity, with the exception of Pythia-1B, larger dataset size postpones it, and quality and domain curricula change where it is active (Section 3.3).

## Limits

- The study is on models up to 12 billion parameters and on classification tasks only; the paper also notes that it does not explore alternative paradigms such as chain-of-thought prompting (Section 7).
- The competition is measured on selected checkpoints (16 intermediate plus final by default), and the paper notes that other numbers of checkpoints give similar results in Appendix B.1 (Section 3.1).
