---
type: result
summary: In two architecturally identical networks trained from different initializations on CIFAR-10, an intermediate layer has similar large principal components.
rigor: empirical
provenance: published
source: "[[kornblith2019similarity]]"
locator: "Section 2.1, Figure 1"
assumes: ["[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
review: draft
---

Two architecturally identical networks trained on [[CIFAR-10]] from different random initializations develop representations whose large principal components are similar: an intermediate layer of one network and the same layer of the other place the examples of the CIFAR-10 test set in almost the same arrangement when each is projected on its own first two principal components. Since the Euclidean distance between two examples depends mostly on the large principal components, the distances between examples are similar across the two networks.

```quote
Neural networks trained from different random initializations develop representations with similar large principal components, as shown in Figure 1. Consequently, Euclidean distances between examples, which depend primarily upon large principal components, are similar across networks. These distances are meaningful, as demonstrated by the success of perceptual loss and style transfer (Gatys et al., 2016; Johnson et al., 2016; Dumoulin et al., 2017).
```

## Method

The layer is an intermediate layer of a convolutional network, and the projection is computed on the examples of the CIFAR-10 test set. The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer, so those parts of the setup are not conditions here.

## Remarks

- This is the observation behind the source's argument that a similarity index should not be invariant to a general invertible linear transformation: such an index ignores the scale of directions in the activation space, and the scale is what this result says is shared ([[kornblith2019similarity]], Section 2.1).
- The source does not quantify the agreement of the principal components; the figure is a scatter plot, and the quantitative statement about the same layers is the accuracy of the layer correspondence.
