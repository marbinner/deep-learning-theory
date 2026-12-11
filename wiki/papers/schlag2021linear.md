---
type: paper
title: "Linear Transformers Are Secretly Fast Weight Programmers"
authors: [Imanol Schlag, Kazuki Irie, Jürgen Schmidhuber]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning, PMLR 139:9355–9366"
arxiv: "2102.11174"
summary: Shows that a self-attention layer with the softmax removed is a fast weight programmer with an additive outer-product update rule, infers a memory-capacity limit, and proposes a delta-rule update and new feature maps.
review: draft
---

## What it shows

- Shows the formal equivalence between linearised self-attention mechanisms and Fast Weight Programmers from the early '90s: removing the softmax from a self-attention layer makes its update the accumulation of additive outer products of keys and values, and its output a matrix-vector product, which is the fast-weight update and retrieval of a fast weight programmer.
- Recasts linearised-softmax attention variants (element-wise feature maps, random-feature approximations) as fast weight programmers with a normalisation denominator.
- Infers a memory-capacity limitation: because information is stored in a matrix and retrieved by matrix multiplication, storing more associations than the key space has dimensions makes retrieval interfere, and the model may enter an overcapacity regime; the argument is demonstrated on toy retrieval tasks.
- Proposes the delta-rule-like programming instruction of the [[DeltaNet]] layer, with a model-generated write strength, so the memory can correct the value currently paired with a key, and a deterministic parameter-free projection (DPFP) that raises the key-space dimension without random features.
- Experiments on synthetic retrieval and WikiText-103 language modelling show the delta rule beats the sum update rule, and the WMT14 English–German translation experiment shows that DPFP outperforms both the element-wise feature map of the Linear Transformer and the random-feature approximation of the [[Performer attention|Performer]] when the dot-product dimension is small, a trade-off between simplicity and performance.

## Limits

The equivalence is between the layer and the fast-weight controller of the early '90s; the capacity argument is heuristic, resting on orthogonality of keys and on tensor-product representation theory. The experiments are on small synthetic retrieval tasks, machine translation and language modelling, not on in-context regression, and the paper does not analyse what the layer computes on in-context regression tasks.