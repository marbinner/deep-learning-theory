---
type: paper
title: "Implicit Regularization of Gradient Flow on One-Layer Softmax Attention"
authors: [Heejune Sheen, Siyu Chen, Tianhao Wang, Harrison H. Zhou]
year: 2024
venue: "arXiv preprint"
arxiv: "2403.08699"
summary: "Gradient flow on the exponential loss of a one-layer softmax attention model with key and query trained separately has a limit that is a global solution of the associated nuclear-norm SVM, under data and initialization conditions."
review: draft
---

## What it shows

- For a one-layer softmax attention model with a fixed linear prediction head, with the key and query matrices trained separately, gradient flow on the [[Exponential loss|exponential loss]] under the separability assumption (its Assumption 1, the setting of the paper's problem), the equal-scores condition (its Assumption 2, from [[tarzanagh2023transformers]]) and a small initial loss (its Assumption 3) drives the parameter norm to infinity (Lemma 4.2 for diagonal weights) and, under Assumption 3, the empirical loss to its infimum.
- The limit direction of the combined attention weights, the product of the key and query matrices, is a global solution of the nuclear-norm SVM problem ($W_\star$-SVM): for diagonal weights, under the equal-scores condition, a small initial loss, an initialization condition (13) and the assumption that the margin-normalized limit exists (Theorem 4.1); for general weights, under the same conditions plus a structured-data condition (its Assumption 4) and an initialization that satisfies the alignment property of Definition 5.1, which the flow preserves (Theorem 5.1).
- The nuclear norm is what the separate key-query parameterization biases the flow towards, in line with the empirical low-rank structure of pre-trained transformers; the paper compares this with the Frobenius-norm bias of training the combined attention weights directly.
- The paper builds on [[tarzanagh2023margin]], [[tarzanagh2023transformers]] and [[vasudeva2024implicit]], which connected the attention mechanism to a support vector machine problem with the key and query combined into a single weight matrix, and on which this paper builds by training them separately.

## Limits

- The results are conditional on the existence of the margin-normalized limit, which the paper does not prove; it proves only that the norm diverges.
- The data conditions are strong: the optimal tokens of different sequences and their queries are exactly orthogonal, the query of each sequence is parallel to its optimal token, and the non-optimal tokens pair up along the direction of the optimal token (its Assumption 4); the initialization must satisfy the alignment property with respect to the data (its Definition 5.1), or, for diagonal weights, condition (13).
- The analysis covers gradient flow on the exponential loss with key and query trained separately and a fixed linear head; the paper lists more general settings and attention models as future work.