---
type: paper
title: "Discovering modular solutions that generalize compositionally"
authors: [Simon Schug, Seijin Kobayashi, Yassir Akram, Maciej Wołczyk, Alexandra Proca, Johannes von Oswald, Razvan Pascanu, João Sacramento, Angelika Steger]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2312.15001"
doi:
summary: "Shows that a hypernetwork student of a modular teacher linearly identifies the teacher's modules when the training task support is compositional and connected, and proves that this suffices for compositional generalization."
review: draft
---

## What it shows

- Sets up a multi-task teacher–student problem in which each task's network parameters are a sparse combination of teacher modules and the student, a hypernetwork, never sees the task latent code (Section 2, Section 3.1).
- Theorem 1: in the infinite-data limit, a perfect student — one that fits the teacher on every training task — solves every task of every module combination, provided the training distribution has compositional support (every module occurs in some training task), connected support (no subset of modules appears only in isolation) and the student's dimensions match the teacher's; a finite number of i.i.d. tasks per task family, linear in the number of modules, suffices almost surely (Section 3.2).
- Theorem 2: achieving zero loss on every task is equivalent to linear identification — the student's modules are an invertible linear transformation of the teacher's, up to permutation and sign (Section 3.2).
- The conditions are necessary as well as sufficient: the source names compositional support, connected support and a matching hidden dimension (`h` = `hat{h}`) as the three necessary conditions, all other things being equal, and the counterexamples in Appendix A.3 violate each of them (Section 3.2, Appendix A.3).
- Empirically, linear and nonlinear hypernetworks trained by meta-learning reach high out-of-distribution accuracy on held-out module combinations under compositional support and drop below ANIL and MAML when it is non-compositional, while the monolithic architectures fail regardless of support; connected support is required as well — when exactly one module is chosen per task both hypernetworks perform poorly (Section 4.1, Figure 3). The hypernetworks' advantage over the monolithic architectures carries to compositional preference and goal grid worlds (Sections 4.2, 4.3).

## Limits

The theorems are stated in the infinite-data limit for a teacher–student pair of linear hypernetworks with matched dimensions and non-degenerate parameters; the appendix proves them for ReLU and a class of smooth activations. The paper says it cannot guarantee that gradient-based learning reaches the modular solution even when it is the global optimum, and that the situation outside the teacher–student setting, in particular the effect of overparameterization, is less clear.
