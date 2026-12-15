---
type: paper
title: "Sequence Transferability and Task Order Selection in Continual Learning"
authors: ["Thinh Nguyen", "Cuong N. Nguyen", "Quang Pham", "Binh T. Nguyen", "Savitha Ramasamy", "Xiaoli Li", "Cuong V. Nguyen"]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.06544"
summary: Defines total forward and reverse transferability for a task sequence, relates them to continual-learning accuracy, and uses pairwise transferability scores in a greedy heuristic for task ordering.
review: draft
---

## What it shows

- Defines total forward transferability as the average transferability from the model after one task to the next, and total reverse transferability as the average transferability of the final model to every earlier task (Definitions 1 and 2, Eqs. (2)–(3)).
- Reports that replay-based continual-learning algorithms with higher average accuracy generally have higher total forward and reverse transferability, and that on random task sequences average accuracy is well correlated with both measures across Split mutual-CIFAR-10, Split CIFAR-100 and Split tiny-ImageNet (Results 1 and 2, Section 3.3; Section 5.1.4, Table 1).
- Formulates continual task order selection: given batches of unordered tasks, choose a permutation of each batch maximizing average accuracy (Section 4).
- Proposes HCTOS, a greedy algorithm that trains a simple model on a subset of each task, computes pairwise base transferability scores between tasks, and at each step chooses the remaining task with the smallest total transferability score to the other remaining tasks (Algorithm 1, Section 4.1).
- On Split CIFAR-100 with DER++, a buffer of 360, ResNet18 simple models and LogME scores, reports that HCTOS attains higher average accuracy than random ordering in one-batch (20 tasks) and multi-batch (four batches of five) settings, and that the improvement is robust to the number of samples per class and to the choice of base transferability measure (Section 5.2, Figures 2–4; see [[A greedy order chosen from pairwise transferability scores outperforms random order on Split CIFAR-100]]).

## Limits

- The source notes that total forward and reverse transferability require running the continual-learning algorithm to compute exactly; they are approximated with simple models and subsets of data (Section 3.3).
- HCTOS uses only pairwise base transferability scores between a simple model trained on one task and each other task's data, and selects greedily; the experiments compare it with random selection, not with the optimal task order or an order-aware sequence-transferability search (Section 5.2).
- The empirical evaluation uses replay-based continual-learning methods on image classification benchmarks; the paper reports regularization-based results only in the appendix and does not test whether pairwise scores determine the optimal order among all permutations.
