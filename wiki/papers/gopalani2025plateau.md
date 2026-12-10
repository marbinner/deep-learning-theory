---
type: paper
title: "What Happens During the Loss Plateau? Understanding Abrupt Learning in Transformers"
authors: [Pulkit Gopalani, Wei Hu]
year: 2025
venue: NeurIPS 2025
arxiv: "2506.13688"
summary: Studies what happens during the loss plateau of transformers trained on algorithmic tasks, and finds a partial solution, a repetition bias and representation collapse, all tied to the gradual learning of the optimal attention map.
review: draft
---

## What it shows

- Trains one- and two-layer transformers with linear attention on algorithmic tasks (moving-window sum, prefix sum, multi-digit addition, permutation, histogram, reverse, copy and their combinations) with fresh data at every step, and reports [[Transformers on algorithmic tasks show abrupt learning after a loss plateau]]: the loss is stuck at a sub-optimal value for a long time and then drops sharply to its optimal value, with accuracy rising at the same time (Sections 2 and 3).
- Reports that during the plateau the model has already learned a partial solution, that its outputs show a strong repetition bias within about $50$ steps, and that the hidden states of different output positions become nearly parallel, with average cosine similarity reaching about $0.95$ (Sections 3 and 5).
- Reports [[Transformers on algorithmic tasks show abrupt learning after a loss plateau]]: a measure of the attention map's progress towards the optimal pattern increases gradually during the plateau, before the loss drops, and interventions that bias the attention map towards the optimal pattern shorten the plateau and remove the repetitions and the representation collapse, while biasing away from it does the opposite (Section 4).
- Reports that the repetition bias and the representation collapse also occur in the early pre-training of Pythia models from $14$M to $2.8$B parameters and of OLMo-2 $7$B (Section 6).

## Limits

The main experiments are small transformers with linear attention on algorithmic tasks; the paper reports the phenomena also with softmax attention, more layers and heads, other optimizers and hyperparameters (Appendices F and G). The paper does not identify a mechanism that predicts when the drop happens, and it notes that grokking, a fixed-dataset phenomenon, is distinct from the abrupt learning it studies.
