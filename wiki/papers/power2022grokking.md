---
type: paper
title: "Grokking: Generalization Beyond Overfitting on Small Algorithmic Datasets"
authors: [Alethea Power, Yuri Burda, Harri Edwards, Igor Babuschkin, Vedant Misra]
year: 2022
venue: "arXiv preprint"
arxiv: "2201.02177"
doi: 10.48550/arXiv.2201.02177
summary: Reports that small transformers trained on algorithmic binary-operation tables fit the training data long before validation accuracy rises from chance to near perfect, and names this grokking.
review: draft
---

## What it shows

- On binary operation tables of the form `a ∘ b = c`, where the three symbols have no numerical representation, a small transformer first reaches almost perfect training accuracy and only much later, after up to about 1000 times as many steps, reaches high validation accuracy. The clearest example is division modulo 97 trained on half of the table: training accuracy is close to perfect before 1000 steps, and validation accuracy shows little improvement until about 100,000 steps (Section 3.1 and Figure 1).
- The delayed improvement occurs for a range of binary operations, optimizers and dataset sizes, and is most pronounced when the training set is close to the smallest size on which the network generalizes (Sections 3.1 and 3.2).
- As the fraction of the data used for training falls, the number of optimization steps needed to reach $99\%$ validation accuracy grows quickly while the number needed for training accuracy does not (Section 3.1.1 and Figure 1, centre).
- Weight decay has a large effect on data efficiency, more than halving the number of samples needed relative to most other interventions; dropout, gradient noise and a narrow learning-rate window also matter (Section 3.3 and Figure 2, left).
- The learned symbol embeddings sometimes show recognizable structure, such as a circular arrangement for modular addition (Section 3.4).

## Limits

The paper is an arXiv preprint with no journal reference in its record, and its claims are empirical training curves rather than theorems. It does not identify the mechanism of the delayed rise in validation accuracy. The experiments use small transformers on small binary-operation tables; they do not show that the same pattern appears at the scale and data of modern language models. The paper argues that these datasets are a testbed for studying generalization beyond memorization, not that grokking is how large networks generalize in general.
