---
type: result
aliases: [Structured representations predict generalisation on modular addition]
summary: In a toy model on addition without modulo, the accuracy predicted from the parallelogram structure of the embeddings matches the measured accuracy, and generalization coincides with structure appearing in the embeddings.
rigor: empirical
provenance: published
source: "[[liu2022towards]]"
locator: "Section 3.1 and Appendix D, Figure 3; Section 4.2, Figure 1"
about: ["[[Grokking]]"]
review: draft
---

For a toy model that sums the learned embeddings of two input symbols and passes the sum through a decoder, trained on a subset of the pairs of addition without modulo on ten symbols, with 45 training pairs and the addition operation hard-coded in the decoder, the accuracy on the whole dataset agrees with the accuracy predicted from the [[Representation quality index|parallelogram structure]] of the embeddings. In Figure 3 the two accuracies are plotted against the training fraction with one dot per random seed, and the paper reports that they align well for one-dimensional embeddings. The predicted accuracy is the fraction of the whole dataset in the set obtained by adding to the training pairs every pair that the parallelograms of the embeddings, and the relations they imply, derive.

For a transformer trained on a [[Modular addition task]] with $P = 53$ and 256-dimensional embeddings, the first two principal components of the embeddings show no structure early in training. Validation accuracy starts to increase, and perfect generalization coincides with the first two principal components of the embeddings forming a circle.

## Method

The toy model sums the embeddings of the two input symbols and passes the sum through a decoder, with one-dimensional embeddings, a training set of 45 pairs and a validation set of 10, and the addition operation hard-coded in the decoder. For this setting of Section 4.1 the paper trains the embeddings with Adam at a learning rate in $[10^{-5},10^{-2}]$ with zero weight decay and the decoder with AdamW at a learning rate in $[10^{-5},10^{-2}]$ with weight decay in $[0,10]$ for regression or $[0,20]$ for classification. The predicted accuracy is computed by closing the set of training pairs under the parallelogram relations found in the embeddings, and the measured accuracy is that of the trained model.

The transformer has 256-dimensional learned embeddings for the symbols and a decoder-only transformer, with the operation symbol left out and the outputs of the last layer concatenated and passed to a linear classifier; the embeddings are trained with learning rate $10^{-3}$ and no weight decay, and the decoder with a range of learning rates and weight decays. The embeddings are projected on their first two principal components at checkpoints through training.

## Remarks

The agreement between predicted and measured accuracy is checked for one-dimensional embeddings with the addition operation hard-coded in the decoder, the setting the paper states. The paper says that the index is too restrictive in higher dimensions, where a representation may have the useful structure in one direction and arbitrary values in the others, and that a definition that accounts for what the decoder keeps would be needed. The circle in the projection is evidence of structure, not a proof that the structure causes the generalization; the paper adds that projecting the embeddings at initialization onto the principal axes at the end of training shows some of the structure required for generalization already exists before training, which it reads as a connection with the Lottery Ticket Hypothesis.
