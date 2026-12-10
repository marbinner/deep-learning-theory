---
type: result
summary: On ten-layer convolutional networks trained from different initializations on CIFAR-10, centered kernel alignment finds the corresponding layer of another network where CCA does not.
rigor: empirical
provenance: published
source: "[[kornblith2019similarity]]"
locator: "Section 6.1, Table 2 and Figure 2"
assumes: ["[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
review: draft
---

Ten architecturally identical ten-layer [[Convolutional networks|convolutional networks]] are trained on [[CIFAR-10]] from ten different random initializations. For each layer of one network, the most similar layer of another network is taken, and the question is whether it is the layer in the same position. [[Centered kernel alignment (definition)|Centered kernel alignment]] with a linear kernel answers correctly in 99.3% of the cases, and with RBF kernels in 80.6% to 99.3%, while the other indexes tried answer correctly in 1.4% to 45.4% of them: 1.4% and 10.6% for the two summaries of canonical correlation analysis, 9.9% and 15.1% for SVCCA, 11.1% for projection-weighted CCA, 45.4% for linear regression and 22.2% for linear HSIC. Two networks of the same architecture trained from different initializations therefore have corresponding layers that a similarity index can find, and the indexes invariant to invertible linear transformation do not find them.

```quote
We propose a simple sanity check for similarity indexes: Given a pair of architecturally identical networks trained from different random initializations, for each layer in the first network, the most similar layer in the second network should be the architecturally corresponding layer. We train 10 networks and, for each layer of each network, we compute the accuracy with which we can find the corresponding layer in each of the other networks by maximum similarity. We then average the resulting accuracies. [...] Figure 2 and Table 2 show that CKA passes our sanity check, but other methods perform substantially worse.
```

## Method

The networks are the ten-layer convolutional networks of the source's Appendix E, based on All-CNN-C, with batch normalization, a final linear layer after global average pooling, and the logits layers excluded from the comparison. The similarity between two layers is computed on the CIFAR-10 training set, and the accuracy of a pair of networks is the fraction of the layers of one whose most similar layer in the other is the corresponding one, averaged over the pairs of the ten networks. The RBF kernels use a bandwidth that is a fraction of the median Euclidean distance between examples, at 0.2, 0.4 and 0.8 of it. The source reports that it selected no truncation threshold for SVCCA that revealed the layer structure, and that its results agree with Appendix E of the paper that introduced SVCCA.

The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer, so those parts of the setup are not conditions here.

## Remarks

- The index that passes is not invariant to invertible linear transformation, and that is the point of the source's Theorem 1: an index that is gives the same answer for any two layers of width at least the number of examples ([[kornblith2019similarity]], Section 2).
- The same check on transformer encoders is reported in Appendix F.1 of the source, where all the indexes pass it; there the source notes that CCA cannot capture the difference in feature scale between the feed-forward and self-attention sublayers.
- The source's accuracy is a property of the index, not a measure of how similar the two networks are: a high value says that the correspondence between layers is recoverable, not that the activations agree.
