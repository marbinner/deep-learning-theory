---
type: result
aliases: [Structured representations predict generalisation on modular addition]
summary: In a toy model on addition without modulo, the accuracy predicted from the parallelogram structure of the embeddings matches the measured accuracy, and generalization coincides with structure appearing in the embeddings.
rigor: empirical
provenance: published
source: "[[liu2022towards]]"
locator: "Section 3.1 and Appendix D, Figure 3; Section 4.2, Figure 1"
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
about: ["[[Grokking]]"]
review: draft
---

For a toy model that sums the learned embeddings of two input symbols and passes the sum through a decoder, trained on a subset of the pairs of addition without modulo on ten symbols, with the addition operation hard-coded in the decoder, the accuracy on the whole dataset agrees with the accuracy predicted from the [[Representation quality index|parallelogram structure]] of the embeddings. The check runs over training-set ratios: in Figure 3 the two accuracies are plotted against the training fraction with one dot per random seed, and the paper reports that they align well for one-dimensional embeddings. The predicted accuracy is the fraction of the whole dataset in the set obtained by adding to the training pairs every pair that the parallelograms of the embeddings make predictable: a pair $(a, s)$ is in the set when some training pair $(a', s')$ has embeddings that form a parallelogram with those of $a$ and $s$. The two pairs then have the same sum of embeddings, and the decoder gives both the same output.

```quote
Given a training set $D$ and a representation $\mathbf{R}$, if $(i,j)$ is a validation sample, can the neural network correctly predict its output [...] The first equality holds only when $\mathbf{E}_{i}+\mathbf{E}_{j}=\mathbf{E}_{m}+\mathbf{E}_{n}$ (i.e., $(i,j,m,n)$ is a parallelogram). [...] Finally, the expected accuracy from a dataset $D$ and a parallelogram set $P$ is: [...] which is the estimated accuracy (of the full dataset), and $P=P(\mathbf{R})$ is defined on the representation after training. On the other hand, accuracy ${\rm Acc}$ can be accessed empirically from trained neural network. We verified ${\rm Acc}\approx\widehat{\rm Acc}$ in a toy setup (addition dataset $p=10$, 1D embedding space, hard code addition), as shown in Figure 3 (c). Figure 3 (a)(b) show ${\rm Acc}$ and $\widehat{\rm Acc}$ as a function of training set ratio, with each dot corresponding to a different random seed. The dashed red diagonal corresponds to memorization of the training set, and the vertical gap refers to generalization.
```

For a transformer trained on a [[Modular addition task]] with $P = 53$ and 256-dimensional embeddings, the first two principal components of the embeddings show no structure early in training. Validation accuracy starts to increase, and perfect generalization coincides with the PCA projecting the embeddings into a circle in 2D.

## Method

The toy model sums the embeddings of the two input symbols and passes the sum through a decoder, with one-dimensional embeddings, a training set of 45 pairs and a validation set of 10, and the addition operation hard-coded in the decoder. For this setting of Section 4.1 the paper trains the embeddings with Adam at a learning rate in $[10^{-5},10^{-2}]$ with zero weight decay and the decoder with AdamW at a learning rate in $[10^{-5},10^{-2}]$ with weight decay in $[0,10]$ for regression or $[0,20]$ for classification. The predicted accuracy is computed as Eq. (13) of the source, which takes the fraction of the whole dataset over the set of Eq. (12): the training pairs together with every pair that the embeddings form a parallelogram with a training pair, and the measured accuracy is that of the trained model.

The transformer has 256-dimensional learned embeddings for the symbols and a decoder-only transformer, with the operation symbol left out and the outputs of the last layer concatenated and passed to a linear classifier; the embeddings are trained with learning rate $10^{-3}$ and no weight decay, and the decoder with a range of learning rates and weight decays. The embeddings are projected on their first two principal components at checkpoints through training.

## Remarks

The agreement between predicted and measured accuracy is checked for one-dimensional embeddings with the addition operation hard-coded in the decoder, the setting the paper states. The paper does not expect that agreement to extend to high-dimensional embeddings: there its index is too restrictive, since a representation may hold the useful structure in one direction and arbitrary values in the others while the model still generalizes if the decoder keeps the useful dimension, and it says it would be interesting to define an index that takes the role of the decoder into account. The paper says that no choice of dimensionality reduction is guaranteed to find structure and that it is therefore challenging to show explicitly that generalization only occurs when a structure exists; it adds that projecting the embeddings at initialization onto the principal axes at the end of training shows that some of the structure required for generalization exists before training, hinting at a connection with the Lottery Ticket Hypothesis. The source names no training-set size for the check of Figure 3: it plots both accuracies against the training data fraction, and the 45/10 split of the Method above is that of the phase-diagram experiment of its Section 4.1.
