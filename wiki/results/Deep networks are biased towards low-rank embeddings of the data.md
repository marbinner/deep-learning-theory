---
type: result
summary: On least-squares regression and on image classification, deeper linear and non-linear networks map their inputs to embeddings of lower effective rank, at initialization and after training, under many optimizers.
rigor: empirical
provenance: published
source: "[[huh2023low]]"
locator: "Observations 3.1 to 3.4 and Section 3.1"
assumes: ["[[Squared loss]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization]
shows: ["[[Low-rank bias]]"]
quantity: ["[[Effective rank of a matrix (definition)]]"]
models: ["[[Matrix factorization]]"]
architectures: ["[[Convolutional networks]]"]
supports: ["[[Deeper networks map more parameter volume to low-rank embeddings]]"]
review: draft
---

The source varies the depth of a network and measures the [[effective rank of a matrix (definition)|effective rank]] $\rho$ of the [[feature Gram matrix (definition)|feature Gram matrix]] $G$ of the features it computes, and reports four observations, all in the same direction. On least-squares tasks with linear networks, and on classification with non-linear ones, deeper networks map their inputs to embeddings of lower effective rank: at random initialization the distribution of $\rho$ shifts to lower values with depth (Observation 3.1); after training with [[Gradient descent (definition)|gradient descent]] to zero training error, the converged solution of a deeper network has lower effective rank than that of a shallower one, even when both reach zero training error (Observation 3.2); the same holds under momentum, ADAM, L-BFGS and CMA-ES, all of which reach zero training loss, and under random search, which the source runs as $100{,}000$ random initializations keeping the best sample and which does not reach zero training loss (Observation 3.3); and re-initializing a shallow network with the layer distribution of a deep one does not remove the effect, the depth still controlling the effective rank of the converged solution (Observation 3.4).

```quote
Randomly initialized deep nets are biased to correspond to Gram matrices with a low effective rank. [...] Deep neural networks trained with gradient descent also learn to map data to simple embedding with low effective rank. [...] Deep neural networks trained with common and natural choices of optimizers also exhibit the low-rank embedding bias. [...] Deep neural networks are biased towards learning low effective-rank embeddings and are insensitive to initialization.
```

## Method

The measurements are those of the source. Linear networks of varying depth, with input, output and hidden dimensions $32$, are sampled with uniform or Gaussian weights ($4096$ samples) and trained on least-squares tasks to zero training error; non-linear networks are compared at the zero-training-error regime. The Gram matrix is computed with $256$ random inputs on the test set, with the cosine kernel, and $\rho$ is its spectral entropy. On classification, a CNN of $4$ convolutional and $2$ fully connected layers is trained on CIFAR10 and CIFAR100 with SGD and momentum $0.9$; linear over-parameterization of the layers, at expansion factor $4$, is the intervention. The optimizer ablation repeats the least-squares experiment with Nesterov momentum, ADAM, L-BFGS, CMA-ES and random search, five runs per optimizer; every model reaches zero training loss except random search, which the source runs as $100{,}000$ random initializations keeping the best sample. The initialization ablation trains for $4000$ epochs with the best learning rate per depth, and on the right of the source's Figure 12 initializes the shallow models with the layer distribution of a $32$-layer network.

## Remarks

- The observations are empirical and cover the depths, widths, datasets and optimizers of the source. They do not say that a deeper network always finds a lower-effective-rank solution: the source's own Figure 3 shows a depth at which training fails to reach zero error on high-rank tasks.
- The Gram matrix is computed on the features before the last layer. For a linear network the source reports an almost one-to-one relationship between the effective rank of the weight matrix and that of the Gram matrix (Appendix L of [[huh2023low]]); for a non-linear network the rank of the Gram matrix is not the rank of a map.
- The source writes the Gram matrix as `K` and the feature vector as `\phi_i`; this page follows [[Feature Gram matrix (definition)]] and writes them $G$ and $\psi_i$. Its networks are written `W_1, ..., W_d` and its task rank is `rank(W*)`. The source's `\rho` is the effective rank $\rho$ of [[Effective rank of a matrix (definition)]].
- These observations are what the conjecture [[Deeper networks map more parameter volume to low-rank embeddings]] proposes to explain.
