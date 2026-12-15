---
type: paper
title: "Data-CUBE: Data Curriculum for Instruction-based Sentence Representation Learning"
authors: ["Yingqian Min", "Kun Zhou", "Dawei Gao", "Wayne Xin Zhao", "He Hu", "Yaliang Li"]
year: 2024
venue: "Findings of the Association for Computational Linguistics: ACL 2024"
arxiv: "2401.03563"
doi: "10.18653/v1/2024.findings-acl.816"
summary: Orders instruction-based sentence-representation training tasks by a pairwise representation-similarity traveling-salesman objective solved by simulated annealing, together with an easy-to-difficult instance curriculum.
review: draft
---

## What it shows

- Identifies cross-task interference between neighboring mini-batches as a source of underfitting in multi-task instruction-based sentence representation learning (Section 1, Figure 1).
- Estimates pairwise cross-task interference risk as proportional to minus the cosine similarity of mean task representations from a pre-learned INSTRUCTOR model (Section 4.2.1, Eqs. (4)–(5)).
- Formulates the task order as a traveling-salesman problem minimizing the sum of pairwise interference risks over adjacent tasks, including the wrap-around edge, and solves it by simulated annealing (Section 3.2 Eq. (1), Section 4.2.2 Eqs. (6)–(7), Algorithm 1).
- Adds an instance-level curriculum that sorts instances within each task from easy to difficult by the positive-negative similarity gap (Section 4.3).
- Reports that Data-CUBE improves the INSTRUCTOR-large backbone on 28 MTEB downstream tasks across STS, reranking, clustering and pair classification, and that ablating either the task-level order or the instance-level order reduces the gain (Section 5.3 Table 1, Section 5.4.1 Table 3; see [[Data-CUBE improves instruction-based sentence representations on MTEB]]).

## Limits

- The task-level objective assumes that the accumulated interference of an order is the sum of pairwise risks of adjacent tasks, including the last and first, so it includes no interaction among three or more tasks except through that pairwise sum (Section 3.2 and Section 4.2).
- The interference risk is a heuristic proportional to negative cosine similarity of mean query representations from a fixed pre-trained model, not a measured effect of training on one task followed by another (Section 4.2.1).
- The task order is a suboptimal simulated-annealing solution, and the experiments compare against the INSTRUCTOR backbone and random-order baselines rather than the exact optimal task order.
