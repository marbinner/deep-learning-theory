---
type: paper
title: "Tensor Programs V: Tuning Large Neural Networks via Zero-Shot Hyperparameter Transfer"
authors: ["Greg Yang", "Edward J. Hu", "Igor Babuschkin", "Szymon Sidor", "Xiaodong Liu", "David Farhi", "Nick Ryder", "Jakub Pachocki", "Weizhu Chen", "Jianfeng Gao"]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2203.03466"
doi:
summary: "Shows that the standard parametrization of a network has an optimal learning rate that shifts with width while the Maximal Update Parametrization keeps it stable, so hyperparameters tuned on a small model transfer to a large one."
review: draft
---

A neural network is a map from its hyperparameters and its architecture to its training dynamics, and the paper asks which parametrizations make the optimal hyperparameters stable as the width grows. In the standard parametrization (SP) the optimal learning rate of a two-hidden-layer MLP on CIFAR-10 shifts by roughly an order of magnitude as the width grows from 256 to 8192 (Figure 3), and the same instability of the optimal learning rate across width holds for Transformers on wikitext-2 (Figure 1, left). In the Maximal Update Parametrization ($\mu$P) of [[yang2021feature]], where each layer is updated on the same order during training regardless of width, many optimal hyperparameters remain stable as the model size changes (the abstract); the paper's Table 2 lists the hyperparameters it transfers. The paper builds $\mu$Transfer on this: parametrize the target model in $\mu$P, tune the hyperparameters indirectly on a smaller model, and copy them zero-shot to the full-sized model. Verified on Transformers and ResNets; the BERT-large and GPT-3 comparisons are Transformer transfers: pretraining hyperparameters transferred from a 13M-parameter model outperform published BERT-large numbers, and those transferred from 40M outperform published 6.7B GPT-3 numbers at 7% of the pretraining cost.

> [!notation]
> - $\mu$ — the symbol the paper uses for the Maximal Update Parametrization, written $\mu$P.

## Limits

- The stability of hyperparameters in $\mu$P is empirical: the paper tunes on small models and measures, and the theory behind it is that of [[yang2021feature]], whose proofs cover MLPs and stochastic gradient descent.
- The intuition for Adam-based $\mu$P in Appendix J is new at the time of writing; its formalization is deferred to an upcoming paper.
- Transfer is verified on the architectures and tasks tried (Transformers, ResNets, BERT, GPT-3 pretraining); the paper does not claim it for every architecture or optimizer.

## Remarks

- The paper is the fifth in the Tensor Programs series; its reference [57] is [[yang2021feature]], which proposes $\mu$P.
- The arXiv record dates the first version 2022-03-07, and the comment says the paper is NeurIPS 2021; this note gives the publication year 2021.