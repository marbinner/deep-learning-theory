---
type: paper
title: "Towards Automated Circuit Discovery for Mechanistic Interpretability"
authors: [Arthur Conmy, Augustine N. Mavor-Parker, Aengus Lynch, Stefan Heimersheim, Adrià Garriga-Alonso]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2304.14997"
summary: Systematizes the workflow of circuit research and introduces ACDC, an algorithm that discovers a circuit by pruning edges of a model's computational graph, evaluated against hand-found circuits and two baselines.
review: draft
---

## What it shows

- Sets out the workflow that circuit research follows in three steps: choose a behaviour, a dataset and a metric; choose a granularity and so a computational graph of the model; and iteratively prune components and connections with patching experiments until the circuit is as small as it can be while keeping the behaviour.
- Introduces **Automatic Circuit DisCovery** (ACDC): starting from the output node, it visits the nodes of the graph from output to input and removes an edge whenever the KL divergence between the whole model's predictions and those of the subgraph rises by less than a threshold. Edges outside the subgraph are replaced by their activations on a corrupted input.
- Compares ACDC with two baselines adapted to the same task, subnetwork probing (which learns a mask over components) and head importance score for pruning, on five circuits from earlier work: IOI, Docstring, Greater-Than, and two tracr tasks.
- Finds that ACDC has a higher area under the ROC curve than both baselines on the IOI, Greater-Than and tracr-reverse tasks, but that it is not robust and fails on the two tracr tasks when corrupted activations are used; the circuits are recovered exactly when activations are patched with zeros there.
- Reports that ACDC selects 68 of the 32,000 edges of GPT-2 small on the Greater-Than task, all of them found by hand in earlier work, and that it recovers 5 of the 5 component types of that circuit.
- Finds that no method recovers the components that are actively harmful to the behaviour, such as the negative heads of the IOI circuit, when optimizing for logit difference, and that they are recovered with low KL divergence only at very small thresholds.

## Limits

The ground-truth circuits are those reported by earlier authors, which the paper says are likely to include extraneous edges and to miss important ones, so the comparison has no independent standard. The methods optimize a single metric and systematically miss components that hurt performance. The published version is a conference paper and the experiments are on circuits of GPT-2 small and small transformers, not on larger models.
