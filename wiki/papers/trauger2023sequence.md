---
type: paper
title: "Sequence Length Independent Norm-Based Generalization Bounds for Transformers"
authors: [Jacob Trauger, Ambuj Tewari]
year: 2024
venue: "Proceedings of The 27th International Conference on Artificial Intelligence and Statistics (AISTATS 2024), PMLR 238, pp. 1405--1413"
arxiv: "2310.13088"
summary: Proves norm-based covering-number and Rademacher-complexity generalization bounds for single-layer and multi-layer transformers that do not depend on the input sequence length.
review: draft
---

## What it shows

- Proves three covering-number bounds for bounded linear transformations under different input and matrix norm restrictions, each independent of the number of input points (Lemma 3.1 to Lemma 3.6).
- Bounds the Rademacher complexity of a single-layer Transformer in terms of its norm bounds and the sample size, with no explicit dependence on the sequence length (Theorem 4.1 and Corollary 4.1.1).
- Reworks the multi-layer covering-number argument of Edelman et al. (2022) for arbitrary linear covering-number bounds and obtains a multi-layer Transformer covering-number bound independent of sequence length (Theorem 4.2 and Corollary 4.2.1).
- Applies the bound to masked-word prediction with the cross-entropy loss and to a simulated sparse-majority data set, reporting no trend in the generalization gap across sequence lengths from 20 to 200 (Sections 5 and 6, Figure 2).

## Limits

The bounds are worst-case norm-based bounds for classes of bounded-norm Transformers, not guarantees for the particular functions found by training. The empirical study trains a single-layer Transformer with two heads and embedding dimension 64 on one synthetic sparse-majority task, and the paper notes that its accuracy plateau is an observation it does not explain (Section 6). The paper leaves sharpening the linear covering-number bounds and extending them to other norm combinations to future work (Section 7).
