---
type: paper
title: "Linear Mode Connectivity in Multitask and Continual Learning"
authors: [Seyed Iman Mirzadeh, Mehrdad Farajtabar, Dilan Gorur, Razvan Pascanu, Hassan Ghasemzadeh]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2010.04495"
url: https://openreview.net/forum?id=Fmg_fQYUejf
summary: Finds that the solution of a multitask objective trained from the continual solution of a first task is joined to the continual minima by a linear path of low loss, and builds the Mode Connectivity SGD algorithm on it.
review: draft
---

## What it shows

- The multitask solution, trained on two tasks together from the solution $\hat{w}_1$ of task 1, is connected to the continual minima $\hat{w}_1$ and $\hat{w}_2$ by a linear path of low validation loss, on rotated MNIST and split CIFAR-100, while the loss along the segment between the continual minima themselves increases (Section 2.1).
- The connectivity breaks when the multitask solution is trained from a different initialization, and when the structure shared between the tasks is destroyed by input noise, label corruption or removal of classes (Appendix B).
- The direction from the first-task solution to the multitask solution lies in the subspace spanned by the low-curvature eigenvectors of the first task's Hessian, while the direction to the continual solution lies among the top eigenvectors; the authors present this as a smoothness argument supported by Hessian overlaps in one benchmark, not as a theorem (Section 3).
- Proposes Mode Connectivity SGD, which minimizes the average loss along the segments to the previous minima together with the current task, with a replay buffer standing in for the past tasks, and reports that it outperforms five continual learning methods on 20-task permuted MNIST, rotated MNIST and split CIFAR-100, with the gap growing as the number of tasks grows to 50 (Sections 4 and 5).

## Limits

The paper is empirical. The setting is a continual learning one: the two endpoints are the solution of a first task and a solution of two tasks trained together, and the multitask solution deliberately starts from the continual one, a choice the authors make to minimize confounding factors. The curvature explanation is supported by measurement on one benchmark, and the Euclidean-distance and CKA comparisons are on the same benchmarks.
