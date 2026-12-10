---
type: paper
title: "On the Theory of Transfer Learning: The Importance of Task Diversity"
authors: [Nilesh Tripuraneni, Michael I. Jordan, Chi Jin]
year: 2020
venue: Advances in Neural Information Processing Systems 33 (NeurIPS 2020)
arxiv: "2006.11650"
summary: Gives statistical guarantees for transfer learning through a shared representation, showing that the sample complexity of a new task depends on the task-specific function class when the training tasks are diverse.
review: draft
---

## What it shows

- Models $t+1$ tasks by composite functions: a shared representation in a function class $\mathcal{H}$ and task-specific functions in a function class $\mathcal{F}$.
- Analyzes a two-stage empirical risk minimizer that first learns the representation from $n$ samples of each of $t$ training tasks and then learns a new task from $m$ fresh samples with the representation held fixed.
- Introduces a notion of task diversity (Definition 3) and proves that the transfer risk of the two-stage procedure is bounded by terms that decay with $nt$ and with $m$, with the leading term divided by the diversity (Theorem 3).
- Instantiates the framework for multitask logistic regression (Theorem 4), multitask deep neural network regression (Theorem 5) and multitask index models (Theorem 6).

## Limits

The guarantees assume a common input distribution across tasks, realizability of the true representation and task functions in the chosen classes, and a bounded Lipschitz loss. The paper analyzes linear probing of the learned representation and says that extending the results to fine-tuning the representation is future work.