---
type: paper
title: "Faith and fate: Limits of transformers on compositionality"
authors: [Nouha Dziri, Ximing Lu, Melanie Sclar, Xiang Lorraine Li, Liwei Jiang, Bill Yuchen Lin, Peter West, Chandra Bhagavatula, Ronan Le Bras, Jena D. Hwang, Soumya Sanyal, Sean Welleck, Xiang Ren, Allyson Ettinger, Zaid Harchaoui, Yejin Choi]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.18654"
summary: Represents three compositional tasks as computation graphs, reports that transformer language models solve them by matching training subgraphs and fail as the graphs grow, and argues that errors compound with the number of steps.
review: draft
---

## What it shows

- Represents a compositional task as the static computation graph of the algorithm that solves it, with the reasoning depth and the reasoning width as measures of its complexity (Section 2).
- Zero-shot and few-shot accuracy of GPT-3, ChatGPT and GPT-4 on multi-digit multiplication, logic grid puzzles and a dynamic-programming problem falls from near perfection to zero as the problem size grows (Section 3.1, Figure 2).
- After exhaustive fine-tuning on all instances up to a maximum size, GPT-3 is near-perfect on the sizes and splits seen in training and fails on instances whose computation graphs are deeper or wider than those in training; training on question-scratchpad pairs does not remove the failure (Section 3.1, Figures 4 and 5).
- Full computation subgraphs of a test instance appear more often in the training data for correctly predicted instances than for wrongly predicted ones (Section 3.2.2, Figure 6).
- Single-step operations are mostly correct while the share of correct nodes falls to zero with the layer of the computation graph, and propagation errors outnumber local errors (Section 3.2.3, Figure 7).
- Propositions 4.1 and 4.2 bound the probability of a correct answer when a task needs many independent applications of a function or many iterations of one, under an assumption that the errors of the estimator of the single step are independent and that the probability of recovering from a mistake is small (Section 4, Appendix D).

## Limits

- The empirical part is about three tasks and the models that were available to the authors; the paper says it could not push the limits further for lack of compute and access to larger models (Section 5).
- The propositions are stylized: they assume independent errors of the one-step estimator and a bounded probability of recovery, and the paper calls them arguments rather than a characterization of trained transformers (Section 4).
- The claim that models solve the tasks by linearized subgraph matching is supported by the frequency analysis of Section 3.2.2, not by an inspection of the computation the network performs.
