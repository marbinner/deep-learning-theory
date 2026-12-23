---
type: paper
title: "An Optimal Control Approach to Sequential Machine Teaching"
authors: [Laurent Lessard, Xuezhou Zhang, Xiaojin Zhu]
year: 2018
venue: "Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics (AISTATS 2019), PMLR 89, 2495–2503"
arxiv: "1810.06175"
summary: "Treats the choice of a new training example for each step of gradient descent on least squares as an optimal control problem, and computes the shortest sequences that lead the weights to a given target."
review: draft
---

## What it shows

- **The question.** A teacher knows the learning algorithm, its start $w(0)$ and a target. In each step it chooses one example with a bounded input and a bounded label. The learner makes a step of gradient descent on the squared error of a linear model on this example. The aim is to reach the target in as few steps as possible.
- **The approach.** In the limit of small steps this is a problem of time-optimal control. The Pontryagin maximum principle gives a necessary condition for the best sequence (Section 2).
- **Structure.** The authors show that the problem for least squares is in fact a problem in two dimensions, whatever the number of weights (Section 3).
- **Results.** In three examples the sequences found by numerical optimization have 151, 153 and 259 steps. A greedy teacher needs 219, 241 and 310 (Figure 1).

## Limits

- The teacher sees the state and may give a different example in each step. Only the end point is prescribed, not the path.
- The learner is a linear model.
- What is said here was read in version 2 on arXiv, of October 2018: the abstract and Sections 1 and 2. For the other sections only what the introduction says about them is used.
