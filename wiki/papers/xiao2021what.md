---
type: paper
title: "What Should Not Be Contrastive in Contrastive Learning"
authors: ["Tete Xiao", "Xiaolong Wang", "Alexei A. Efros", "Trevor Darrell"]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2021)"
arxiv: "2008.05659"
summary: "Shows that standard contrastive augmentations impose invariances that hurt downstream tasks, such as rotation prediction, and proposes Leave-one-out Contrastive Learning with separate embedding spaces."
review: draft
---

## What it shows

- Argues that each augmentation encourages invariance to a transformation that can be helpful for some downstream tasks and harmful for others, such as rotation invariance harming a task that predicts which way is up (Sections 1–2).
- Trains MoCo on IN-100 with color jittering, random rotation and texture randomization, and measures linear-probe accuracy on IN-100 and on a 4-class rotation classification task (Section 4, Table 1).
- Adding rotation augmentation to MoCo lowers accuracy on the rotation task from 61.1% to 43.3% and IN-100 top-1 from 81.0% to 79.4% (Table 1); color augmentation affects fine-grained classification on iNat-1k, CUB-200 and Flowers-102 (Table 2), while texture randomization increases robustness on IN-C-100 corruptions and changes ON-13 only marginally (Table 3).
- Proposes LooC, a multi-head architecture with a shared backbone whose separate embedding spaces are each invariant to all augmentations but one, and reports gains over MoCo on iNat-1k, CUB-200, Flowers-102 and robustness benchmarks (Sections 3–4, Tables 1–5).

## Limits

- The experiments use MoCo-v2-style contrastive training on IN-100 with linear evaluation; the paper measures downstream accuracy rather than proving that a particular label is impossible to recover in a model class.
- The proposed solution changes the architecture and objective to keep augmentation-dependent embedding spaces, so it does not retain a single invariant embedding space.
- The downstream tasks and augmentation choices are image benchmarks; whether the same trade-off holds for other modalities is not tested.
