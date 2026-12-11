---
type: paper
title: "Hyena Hierarchy: Towards Larger Convolutional Language Models"
authors: [Michael Poli, Stefano Massaroli, Eric Nguyen, Daniel Y. Fu, Tri Dao, Stephen Baccus, Yoshua Bengio, Stefano Ermon, Christopher Ré]
year: 2023
venue: "International Conference on Machine Learning (ICML 2023), PMLR 202:28043-28078"
arxiv: "2302.10866"
summary: "Introduces Hyena, a subquadratic drop-in replacement for attention built from implicitly parametrized long convolutions interleaved with data-controlled gating."
review: draft
---

## What it shows

- Proposes the Hyena operator: a sequence mixer that replaces attention with interleaved implicitly parametrized long convolutions and data-controlled gating, with cost subquadratic in sequence length (Remark 3.1 gives O(NT log_2 T) per channel), and language-model architectures built from deep stacks of it, and a Vision Transformer with its attention layers replaced by it.
- On recall and reasoning tasks on sequences of thousands to hundreds of thousands of tokens, reports that Hyena improves accuracy by more than 50 points over operators relying on state-space models and other implicit and explicit methods, matching attention-based models.
- Reports a new state of the art among dense-attention-free architectures on language modelling on WikiText103 and The Pile, and reports speedups over highly optimized attention.

## Limits

The results are empirical; the paper's complexity and approximation claims about the implicit convolution parametrization are supported by construction and experiments rather than by generalisation bounds for trained networks.
