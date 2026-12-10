---
type: paper
title: "Transformer Dissection: An Unified Understanding for Transformer's Attention via the Lens of Kernel"
authors: [Yao-Hung Hubert Tsai, Shaojie Bai, Makoto Yamada, Louis-Philippe Morency, Ruslan Salakhutdinov]
year: 2019
venue: "Proceedings of the 2019 Conference on Empirical Methods in Natural Language Processing and the 9th International Joint Conference on Natural Language Processing (EMNLP-IJCNLP)"
arxiv: "1908.11775"
doi: "10.18653/v1/D19-1443"
summary: Reads the attention layer as a kernel smoother over the inputs, with the attention scores as the kernel, and uses this view to analyse the components of self-attention.
review: draft
---

## What it shows

- Formulates self-attention as applying a kernel smoother over the inputs, the kernel scores being the similarities between the inputs; the softmax is realised as a probability function over the keys, and the scaled dot product is an instance of a kernel function.
- Uses the formulation to give a unified understanding of the components of the attention layer: the positional encoding, the multiple heads and the different kinds of attention as choices of kernel and smoothing.

## Limits

The formulation is an interpretation of the layer and a tool for understanding its components; the paper states no generalization or capacity theorem for the smoother, and the empirical part is on the components' effect in existing models.