---
type: paper
title: "In-Context Learning Creates Task Vectors"
authors: [Roee Hendel, Mor Geva, Amir Globerson]
year: 2023
venue: "Findings of the Association for Computational Linguistics: EMNLP 2023"
arxiv: "2310.15916"
summary: Shows that a single hidden-state task vector extracted from the arrow token carries most of the in-context learning accuracy of several open language models.
review: draft
---

## What it shows

- Proposes to separate in-context learning into a learning algorithm that maps demonstrations $S$ to a query-independent **task vector** and a rule application that maps the query and task vector to an output.
- Extracts the task vector as the representation of an arrow token at an intermediate layer when the prompt ends in demonstrations, a dummy query and the arrow, and patches it into a forward pass on the query and arrow alone.
- Across 18 tasks and seven open models (LLaMA 7B, 13B and 30B; GPT-J 6B; Pythia 2.8B, 6.9B and 12B), the separated procedure keeps about 80–90% of the accuracy of regular in-context learning while the no-demonstration baseline reaches 10–20% (Section 3.4, Figure 4, Table 6).
- Task vectors for the same task cluster together and are closer within than across tasks on LLaMA 7B, and their vocabulary projections contain task-describing tokens (Sections 4 and 6).
- In a conflicting-task experiment, injecting the task vector of task B while showing demonstrations of task A makes the model answer task B at high accuracy (Section 5, Table 2).

## Limits

The tasks have single-token outputs and are drawn from 18 simple algorithmic, translation, linguistic and knowledge tasks; the paper says more complex in-context learning may require a more elaborate parameterization than a single task vector. The intermediate layer at which the task vector is extracted is chosen on a development set for each model. The paper does not give a mechanistic explanation of how the task vector is formed or used, and does not report how the pretrained models were initialized. The conflicting-task experiment does not name the model it uses in the main text.
