---
type: assumption
summary: "The ReLU output model of the toy model of superposition, trained on sparse independent features with the importance-weighted mean squared error."
source: "[[elhage2022superposition]]"
locator: "Experiment Setup"
assumes: ["[[Superposition with a ReLU output model (definition)]]", "[[Sparse independent features]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

The setting of the [[Toy model of superposition|toy model of superposition]] in its ReLU output form, as the paper's experiments use it:

- the model is the [[Superposition with a ReLU output model (definition)|ReLU output model]]: the embedding $e = E x$ followed by the entrywise [[Rectified linear activation|rectified]] activation with a bias, $\hat x = \varphi(E^\top e + \nu)$, with the embedding matrix $E \in \mathbb{R}^{m \times N}$ free;
- the features are [[sparse independent features]]: independent, each zero with probability $\pi_0$ and otherwise uniform on $[0,1]$, with the same sparsity for every feature;
- the loss is the importance-weighted mean squared error $\mathcal{L} = \sum_{i=1}^{N} \iota_i \, \mathbb{E}[(\hat x_i - x_i)^2]$, the expectation over the distribution of the features; the paper states no penalty on this loss.

The bias plays two roles that the paper names: it lets the model set a feature it does not represent to its expected value, and a negative bias lets the model discard small positive interference. The rectifier at the output is what makes superposition possible: without it the model is the linear model of the same setting, which represents at most as many features as it has dimensions.

```quote
Concretely, our synthetic data is defined as follows: The input vectors are synthetic data intended to simulate the properties we believe the true underlying features of our task have. We consider each dimension to be a "feature". [...] In practice, we focus on the case where all features have the same sparsity. [...] Our loss is weighted mean squared error weighted by the feature importances
```

> [!notation]
> - $N$ — the number of features.
> - $E$ — the feature embedding matrix; its column $E_{\cdot,i}$ is the direction of feature $i$.
> - $e$ — the embedding of the feature vector in the ReLU output model, $e = Ex$.
> - $\hat x$ — the reconstruction of the feature vector produced by the model.
> - $\nu$ — the output bias vector of the model.

## Remarks

The source writes `b` for the bias and `S` for the sparsity; this setting writes $\nu$ and $\pi_0$, because `b` is a bias vector of a layer and `S` the training sample in this wiki's notation. The source also writes the bias with a minus sign in the phase-change experiment, $\hat x = \varphi(E^\top e - \nu)$; the sign is a convention of that section, and this setting writes the bias as $\nu$ throughout. The paper's experiments report the data distribution, the model and the loss, but not the optimizer, the initialization or the number of training steps. The absolute-value experiment of the same paper changes both the architecture and the target, and so is not this setting: it has separate input and output matrices and computes absolute value, and [[Networks can compute in superposition]] states it.