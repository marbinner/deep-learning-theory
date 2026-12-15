---
type: paper
title: "Sparse Feature Circuits: Discovering and Editing Interpretable Causal Graphs in Language Models"
authors: [Samuel Marks, Can Rager, Eric J. Michaud, Yonatan Belinkov, David Bau, Aaron Mueller]
year: 2024
venue: "arXiv preprint; International Conference on Learning Representations, 2025"
arxiv: "2403.19647"
summary: Discovers circuits whose nodes are sparse-autoencoder features and the autoencoder's reconstruction error terms, measures each node's indirect effect on model behavior, and uses them to debias a classifier.
review: draft
---

## What it shows

- Introduces sparse feature circuits: the model's computation is viewed as a graph whose nodes are the sparse feature activations of an autoencoder and its error terms — the part of an activation the autoencoder does not reconstruct — and each node's approximate indirect effect on a metric of the model's output is computed by attribution patching or integrated gradients on contrastive pairs of inputs.
- Finds that small feature circuits explain a large proportion of model behavior on four subject-verb agreement tasks in Pythia-70M and Gemma-2-2B — around 100 and 500 nodes explain the majority of performance, while around 1,500 and 50,000 neurons are required to explain half — and that removing the residual stream SAE error nodes severely disrupts the model and curtails its maximum performance, while removing the error nodes inside the attention and MLP blocks is less disruptive.
- Finds that task performance can be eliminated by ablating only a few nodes of the feature circuits even when all SAE error terms are left in place, in contrast to the hundreds or thousands of neurons needed for the same effect.
- Introduces Shift, which improves the generalization of a classifier by ablating features that human judges rate task-irrelevant, and shows it debiasing a profession classifier in a worst-case setting where gender is perfectly predictive of the label; and reports that crowdworkers rate sparse features as significantly more interpretable than neurons.

## Limits

Much of the evaluation is qualitative, and the paper says that evaluating dictionaries and circuits without downstream tasks is challenging and that feature labels may vary across annotators and tasks. The error nodes are high-dimensional and coarse-grained, so the paper says they cannot be fairly compared to neurons. The SAEs are trained on random text from The Pile for about 2 billion tokens, and the circuits are studied on Pythia-70M and Gemma-2-2B at the sizes and tasks of the paper.