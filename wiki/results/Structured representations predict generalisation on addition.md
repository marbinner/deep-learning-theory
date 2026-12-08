---
type: result
aliases: [Structured representations predict generalisation on modular addition]
summary: In a toy model on addition without modulo, the accuracy predicted from the parallelogram structure of the embeddings matches the measured accuracy, and generalization coincides with structure appearing in the embeddings.
rigor: empirical
provenance: published
source: "[[liu2022towards]]"
locator: "Section 3.1 and Section 4.2, Figures 3 and 1"
about: ["[[Grokking]]"]
review: draft
---

For a toy model that sums the learned embeddings of two input symbols and passes the sum through a decoder, trained on a subset of the pairs of addition without modulo on ten symbols, with 45 training pairs, the accuracy on the whole dataset agrees with the accuracy predicted from the [[Representation quality index|parallelogram structure]] of the embeddings. The agreement holds across training fractions and random seeds when the embeddings are one-dimensional. The predicted accuracy is the fraction of the whole dataset that can be reached from a training pair through a parallelogram present in the embeddings.

For a transformer trained on a [[Modular addition task]] with $P = 53$ and 256-dimensional embeddings, the first two principal components of the embeddings show no structure early in training. They form a circle at the point where validation accuracy rises, which is the structure of the operation in that projection.

## Method

The toy model sums the embeddings of the two input symbols and passes the sum through a decoder, with one-dimensional embeddings, a training set of 45 pairs and a validation set of 10. The embeddings are trained with Adam and the decoder with AdamW, over a grid of learning rates and decoder weight decays. The predicted accuracy is computed by closing the set of training pairs under the parallelogram relations found in the embeddings, and the measured accuracy is that of the trained model.

The transformer has 256-dimensional learned embeddings for the symbols and a decoder-only transformer, with the operation symbol left out and the outputs of the last layer concatenated and passed to a linear classifier; the embeddings are trained with learning rate $10^{-3}$ and no weight decay, and the decoder with a range of learning rates and weight decays. The embeddings are projected on their first two principal components at checkpoints through training.

## Remarks

The agreement between predicted and measured accuracy is checked for one-dimensional embeddings. The paper says that the index is too restrictive in higher dimensions, where a representation may have the useful structure in one direction and arbitrary values in the others, and that a definition that accounts for what the decoder keeps would be needed. The circle in the projection is evidence of structure, not a proof that the structure causes the generalization.
