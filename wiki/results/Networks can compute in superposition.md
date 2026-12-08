---
type: result
summary: In a sparse-feature model that must compute absolute value through a ReLU hidden layer, the model represents more features than neurons and still approximates the computation.
rigor: empirical
provenance: published
source: "[[elhage2022superposition]]"
locator: "Computation in Superposition"
assumes: ["[[Sparse independent features]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the absolute-value model. The features are [[sparse independent features]] with nonzero values uniform on $[-1,1]$, the target is $y_i = \lvert x_i \rvert$ for each feature $i$, and the model is

$$h = \varphi(W^{(1)}x), \qquad z = \varphi(W^{(2)}h + c),$$

where $\varphi$ is the ReLU activation, $W^{(1)} \in \mathbb{R}^{m \times N}$, $W^{(2)} \in \mathbb{R}^{N \times m}$, and $c \in \mathbb{R}^N$ is the output bias vector. The model is trained on the importance-weighted squared error. The hidden layer must be used, because without it the model could not compute absolute value.

The paper trains this model with $N = 100$ features, $m = 40$ hidden units and importances $\iota_i = 0.8^i$, and varies the sparsity. In the dense regime every neuron represents a single feature and the feature values can be read directly from neuron activations. As the features become sparse, the model represents more features than it has neurons and still approximates absolute value; each neuron then encodes a mixture of features. In intermediate regimes some neurons remain close to monosemantic while others are highly polysemantic.

> [!notation]
> - $h$ — the hidden-layer activation of the absolute-value model, after its ReLU.
> - $z$ — the output vector of the absolute-value model, after its output ReLU.
> - $c$ — the output bias vector of the absolute-value model.
> - $N$ — the number of features.

## Method

The paper trains the model at a range of sparsity levels and visualizes the two weight matrices as neuron stack plots, colouring features by whether they are in superposition and neurons by how many features they carry. It reports that gradient descent finds solutions that usefully approximate the computation even when each neuron encodes a mix of multiple features.

## Remarks

The model uses separate input and output matrices, so the simple relation between the embedding matrix and its transpose that holds in the ReLU output model does not apply. The paper presents the absolute-value experiment as a demonstration that superposition can support computation, not only storage.
