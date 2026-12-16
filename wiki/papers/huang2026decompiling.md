---
type: paper
title: "Discovering Interpretable Algorithms by Decompiling Transformers to RASP"
authors: [Xinting Huang, Aleksandra Bakalova, Satwik Bhattamishra, William Merrill, Michael Hahn]
year: 2026
venue: "International Conference on Machine Learning (ICML 2026)"
arxiv: "2602.08857"
summary: Decompiles GPT-2-style transformers into D-RASP programs; of the eight algorithmic tasks that showed length generalization the length-generalizing models decompile, and of the fourteen formal languages that showed it, nine decompiled.
review: draft
---

## What it shows

- Shows that every GPT-2-style transformer satisfying the Linear Layer Norm Assumption translates exactly into a D-RASP program that computes the same input–output map, explicitly obtained from the transformer's parameters, though the program is exponential in the size of the transformer (Theorem 3.2).
- Turns the translation into a method: causal pruning traces a Pareto frontier of match accuracy against program length by varying sparsity coefficients, and learned components are simplified into primitives; decompilation is declared causally faithful when the match accuracy on inputs of length at most 150 is at least 90% (Section 3).
- Trains decoder-only transformers on inputs of length at most 50 and evaluates at lengths 51 to 150 on eight algorithmic tasks and fourteen formal languages, across layers, heads and widths, following the setup of Huang et al. (2025).
- Reports that of the eight algorithmic tasks that showed length generalization at some hyperparameters, the length-generalizing models can be decompiled and the models that do not length-generalize could not be decompiled; of the fourteen formal languages that showed length generalization, decompilation succeeded on nine, and the three languages that did not show length generalization could not be decompiled (Section 4, Appendix Tables 1 and 2).
- Reads the result as supporting and strengthening the RASP length generalization conjecture of Zhou et al. (2024) and Huang et al. (2025): the presence of length generalization tracks (C-)RASP expressiveness (Section 5).

## Limits

The result is an observation about the models the pipeline was run on, not a theorem: decompilation can fail even when a model implements a short D-RASP algorithm, for example if the Linear Layer Norm Assumption does not hold (the paper's Section 6 and FAQ). The success criterion is a match accuracy of 0.9 on sampled inputs, and the architecture, random seed and training checkpoint all affect whether a model length-generalizes and so whether it decompiles. The training follows the setup of Huang et al. (2025) on synthetic tasks; nothing is measured on natural text, and the decompilation target is the paper's own dialect D-RASP, not the RASP-L language of the conjecture.