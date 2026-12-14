---
type: paper
title: "Grokking: Generalization Beyond Overfitting on Small Algorithmic Datasets"
authors: [Alethea Power, Yuri Burda, Harri Edwards, Igor Babuschkin, Vedant Misra]
year: 2022
venue: arXiv preprint
arxiv: "2201.02177"
summary: Reports that small transformers trained on binary operation tables generalize long after they have fitted their training sets, and names the effect grokking.
review: draft
---

## What it shows

- Trains small decoder-only transformers on equations of a binary operation applied to two symbols, for operations modulo 97 and for the composition of permutations in the group of five elements, with the symbols presented as unrelated tokens and a random fraction of the equations held out.
- Reports [[Grokking of transformers on binary operation tasks]]: validation accuracy stays near chance long after training accuracy is near perfect, then rises to near perfect.
- Reports that the time to generalize rises quickly as the training set shrinks, while the time to fit the training set does not: [[Learning time to generalise grows as the training data shrinks]].
- On the dataset $S_5$, weight decay improves data efficiency more than the other interventions tried, more than halving the number of samples needed compared to most of them; weight decay towards the origin works slightly better than weight decay towards initialization, and gradient noise or Gaussian noise applied to the weights before or after computing the gradients is also beneficial for generalization.
- Embeddings of the symbols sometimes show the structure of the operation: a circle for modular addition and clusters of permutations for the permutation group.

## Limits

The observations are empirical and concern small algorithmic datasets and small transformers. The paper does not identify a mechanism, and it reports that some operations, including the polynomial `x^3 + x y^2 + y mod 97`, were memorized without generalizing at any fraction of the data tried.
