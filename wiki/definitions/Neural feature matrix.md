---
type: definition
kind: object
aliases: [NFM, Neural feature matrix, layer Gram matrix of weights]
summary: The Gram matrix of the weight matrix of one layer of a network, whose eigenvalues and eigenvectors say how the layer scales and rotates its inputs.
source: "[[radhakrishnan2022mechanism]]"
locator: "Section 2"
review: draft
---

Let $W^{(l)}$ be the weight matrix of layer $l$ of a network. The **neural feature matrix** (NFM) of that layer is the Gram matrix of its weights,

$$N^{(l)} = W^{(l)\top} W^{(l)}.$$

Its eigenvectors are the directions in the layer's input space that the weight matrix rotates into distinct output directions, and its eigenvalues the factors by which it scales them; the sources read the construction of the NFM during training as the construction of the layer's features.

> [!notation]
> - $N^{(l)}$ — the neural feature matrix of layer $l$. Here $N$ stands for the matrix, not for a count of samples.

```quote
We can characterize how features $h_{i+1}(x)$ are constructed by understanding how $W_{i}$ scales and rotates elements of $h_{i}(x)$. These scaling and rotation quantities are recovered mathematically from the eigenvalues and eigenvectors of the matrix $W_{i}^{T}W_{i}$, which is the NFM at layer $i$. Hence, to characterize how features are updated in any layer of a trained neural network, it suffices to characterize how the corresponding layer’s NFM is constructed.
```

## Remarks

- The definition is of the Gram matrix of the weights of one layer, not of the activations: it does not depend on the data. The [[Neural feature ansatz]] relates it to the [[Average gradient outer product (definition)|average gradient outer product]] of the network at that layer, which does.
- The sources write the weight matrix of layer $i$ as `W_i` and the NFM as `W_i^T W_i`; the wiki writes $W^{(l)}$ for the weights and $N^{(l)}$ for the NFM, because $W$ and its transpose are reserved.
- [[beaglehole2024average]] measures the neural feature ansatz as the correlation between the neural feature matrix and the square root of the [[Average gradient outer product (definition)|average gradient outer product]] (its Appendix D, following Radhakrishnan et al. 2024a), and separately decomposes the weight matrix as `W = U S V^T` to study the within-class variability metric: the neural feature matrix is the right singular vectors times the squared singular values times their transpose, so when the two matrices are proportional they share the right singular vectors.