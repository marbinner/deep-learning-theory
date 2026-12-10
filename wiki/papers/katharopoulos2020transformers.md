---
type: paper
title: "Transformers are RNNs: Fast Autoregressive Transformers with Linear Attention"
authors: [Angelos Katharopoulos, Apoorv Vyas, Nikolaos Pappas, François Fleuret]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning, PMLR 119:5156–5165"
arxiv: "2006.16236"
summary: "Linearizes the softmax of self-attention through a positive feature map and the associativity of matrix products, giving an autoregressive transformer with linear time, constant memory per step, and an exact recurrent form at inference."
review: draft
---

## What it shows

- Writes softmax attention through a generalized form in which any non-negative similarity function may replace the exponential dot product, and linearizes it by choosing a positive feature map: the output becomes the feature map of the queries applied to the feature map of the keys times the values, instead of the softmax-weighted sum, by the associative property of matrix multiplication.
- Shows the reassociated form has time and memory complexity linear in the sequence length instead of quadratic, because the sum of the outer products of the feature-mapped keys with the values is computed once and reused for every query; with their feature map (elu plus one) the cost is linear in the sequence length times the product of the key and value dimensions.
- Shows that, under a causal mask, this linear attention layer is a recurrent neural network: its state is the accumulated matrix of the outer products, so autoregressive inference costs constant memory per step instead of re-running the whole prefix. They report up to 4000× faster autoregressive prediction on very long sequences, with comparable validation perplexity for inference three orders of magnitude faster.
- Reviews prior kernel-based understanding of attention ([[tsai2019transformer]], which reads attention as applying a kernel smoother over the inputs) and says they use the kernel formulation for speed rather than for understanding; they also observe that a kernel with positive similarity scores makes linear attention converge normally.

## Limits

The paper linearizes the softmax through a positive feature map and the associative property of matrix products, giving linear time, constant memory per step and an exact recurrent form at inference; the empirical section compares it on a synthetic copy task, autoregressive image generation (MNIST, CIFAR-10, the latter at longer sequences) and automatic speech recognition (WSJ), reporting comparable or better quality at lower cost. The paper states no theorem about what the linearized layer computes, and the equivalence to a recurrent network is about inference under a causal mask.
