---
type: result
summary: A linear map with an L1 penalty predicts the units of one network's conv1 and conv2 from a few units of another network's, almost as well as a dense map does.
rigor: empirical
provenance: published
source: "[[li2016convergent]]"
locator: "Section 4, Table 1"
assumes: ["[[ImageNet]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
review: draft
---

A linear mapping layer from the `conv1` layer of one network to the `conv1` layer of another, both trained on [[ImageNet]] from different random initializations, is trained with an L1 penalty on its weights. The prediction error stays close to that of a dense map until the penalty weight exceeds $10^{-3}$, at which point the map is mostly zero: at a penalty of $10^{-2.6}$ it predicts each unit of the target network from an average of 4.7 nonzero weights, and for `conv2` a penalty of $10^{-3}$ leaves 2.5 nonzero weights per predicted unit. A unit of one network is therefore predicted almost as well by a few units of the other as by all of them, which the authors read as evidence that units span low-dimensional subspaces that are common to several networks while the basis vectors inside those subspaces are not.

```quote
Notably, on $\mathsf{conv1}$ and $\mathsf{conv2}$, the prediction errors do not rise much compared to the dense (decay = 0) case with the imposition of a sparsity penalty until after an L1 penalty weight of over $10^{-3}$ is used. [...] That such extreme sparsity does not hurt performance implies that each neuron in one network can be predicted by only one or a few neurons in another network.
```

## Method

The mapping layer is a convolutional layer with a $1 \times 1$ kernel and as many output channels as input channels, so its weights form a square matrix with one row and one column per unit of the layer. It is trained for 4,500 iterations to minimize the sum of squared prediction errors plus the L1 penalty, with both representations taken after the rectifier and each channel normalized to have mean zero and standard deviation $1/\sqrt{N}$, where $N$ is the number of dimensions of the representation at that layer. The reported errors are averages over the layer, for penalties from $0$ to $10^{-1}$. The mapping layers for `conv3` to `conv5` performed poorly even without a penalty, and the source draws no conclusion from them.

The source reports neither the distribution of the initializations, nor the training loss of the two networks, nor their optimizer, so those parts of the setup are not conditions here.

> [!notation]
> - $N$ — the number of dimensions of the representation at a layer, used in the normalization of its channels.

## Remarks

- The source's reading of the result is a code that is a mix of a local code, in the units that match one-to-one, and a slightly distributed one, in the units that a few units predict ([[li2016convergent]], Section 4).
- The result is a statement about the layers of one architecture trained on one dataset, and the source says the poor fit of the higher layers is not understood.
