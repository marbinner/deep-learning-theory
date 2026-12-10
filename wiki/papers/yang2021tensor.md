---
type: paper
title: "Tensor Programs V: Tuning Large Neural Networks via Zero-Shot Hyperparameter Transfer"
authors: ["Greg Yang", "Edward J. Hu", "Igor Babuschkin", "Szymon Sidor", "Xiaodong Liu", "David Farhi", "Nick Ryder", "Jakub Pachocki", "Weizhu Chen", "Jianfeng Gao"]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2203.03466"
summary: Shows that in the maximal update parametrization many optimal hyperparameters stay the same as the model scale changes, and tunes large language models by transferring them from a small model.
review: draft
---

## What it shows

- In the standard parametrization the optimal learning rate of a two-hidden-layer ReLU MLP on CIFAR-10 moves by about an order of magnitude as the width grows from 256 to 8192, while in the maximal update parametrization it is stable, so that the best learning rate for a width-128 model is also the best for a width-8192 model (Section 3, Section 4, Figures 1 and 3).
- Derives the maximal update parametrization for Adam as well as SGD, and for the Transformer, where it also replaces the $1/\sqrt{d}$ scaling of the attention logits by $1/d$ (Table 3, Definition 4.1).
- On pre-LN Transformers trained on wikitext-2, the optimal learning rate, the output-layer multiplier, the initialization standard deviation and the learning-rate schedule are stable across width (Section 4, Figure 4).
- Transferring hyperparameters from a 13M-parameter model outperforms published BERT-large numbers at a tuning cost equivalent to pretraining BERT-large once, and transferring from a 40M-parameter model outperforms published 6.7B GPT-3 numbers at a tuning cost of 7% of pretraining (Abstract).
- Some hyperparameters are not transferred: those that control regularization, such as dropout and weight decay, depend on the model and data size. The transfer across depth, batch size, sequence length and training time holds only above a minimum scale and with caveats; the best initialization standard deviation does not transfer well across depth (Table 1, Section 6.1).

## Limits

- The reason the optimal hyperparameters stabilize across width is the existence of the infinite-width limit of the parametrization, argued in Section 2 and Appendix J; the paper states no theorem that the optimum of a finite network transfers. The transfers across depth, batch size, sequence length and training time are empirical (Table 1, Section 6.1).
- The experiments measure training loss; the paper says that where regularization is the bottleneck, as in finetuning on small datasets, the transfer may not suffice (Section 1).
- The paper tunes and compares models of the Transformer and ResNet families; it does not establish that the same hyperparameters transfer between different data or tasks (Section 1, footnote 2).
