---
type: paper
title: "Finding Alignments Between Interpretable Causal Variables and Distributed Neural Representations"
authors: ["Atticus Geiger", "Zhengxuan Wu", "Christopher Potts", "Thomas Icard", "Noah D. Goodman"]
year: 2024
venue: "Proceedings of the Third Conference on Causal Learning and Reasoning, PMLR 236:160-187"
arxiv: "2303.02536"
summary: Introduces distributed alignment search, which learns by gradient descent a rotation of a neural representation under which a high-level causal model is a constructive abstraction of a network.
review: draft
---

## What it shows

The paper identifies two limits of earlier causal abstraction analyses of networks: the alignment is found by brute-force search over hand-picked locations, and the high-level variables are assumed to align with disjoint sets of neurons. It introduces **distributed interchange interventions**, which rotate a neural representation by an invertible map, fix the coordinates in chosen subspaces to the values they take for source inputs, and rotate back, and **distributed alignment search** (DAS), which learns the rotation by gradient descent on a loss between the intervened network's output distribution and the output of the intervened high-level model. Only the alignment is trained; the network and the high-level model are frozen.

The paper runs DAS on a three-layer feed-forward network trained on hierarchical equality and on a fine-tuned transformer on a natural language inference task. It reports a distributed alignment with 100% interchange intervention accuracy in both cases, and reports that the learned distributed alignment is as good as or better than the closest localist alignment and the best localist alignment found by brute-force search. It also reports a difference between the two tasks: in the NLI case the aligned relation decomposes into representations of the two words, while in the hierarchical equality case the aligned relations do not decompose into representations of the four input objects.

## Limits

The search still has discrete hyperparameters, the target population of variables and the dimension of each subspace, which are chosen rather than learned. The experiments use tasks with a known symbolic solution and models that solve them perfectly; the paper does not establish that a high-level model found this way is the algorithm a network uses on a task where no symbolic solution is known. The reported 100% figures are interchange intervention accuracy on the sampled inputs of those experiments.
