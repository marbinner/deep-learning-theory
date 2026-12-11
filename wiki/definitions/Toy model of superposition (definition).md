---
type: definition
kind: object
summary: A small autoencoder that embeds N sparse features in m dimensions and reconstructs them through an activation, the toy model in which superposition is studied.
source: "[[elhage2022superposition]]"
locator: "Experiment Setup: The Model"
models: ["[[Toy model of superposition]]"]
review: draft
---

The **toy model of superposition** is an autoencoder for a vector of features. Its goal is to project a vector $x \in \mathbb{R}^N$ of $N$ features into a vector $e \in \mathbb{R}^m$ of $m$ dimensions and recover $x$ from $e$, with the parameters of both maps free. It comes in variants that differ only in the activation and in how the two maps are tied:

- **Linear model.** $e = E x$ and $\hat x = E^\top e$: the read-out is the transpose of the embedding, and there is no activation. The paper's own name for this variant is "linear model".
- **ReLU output model.** $e = E x$ and $\hat x = \varphi(E^\top e + \nu)$: the same tied read-out followed by the [[Rectified linear activation|rectified]] activation $\varphi$ applied entrywise, with a bias $\nu \in \mathbb{R}^N$. This is the variant in which the paper first observes superposition, and it is the model of [[Superposition with a ReLU output model (definition)]].
- **Phase-change variant.** $e = E x$ and $\hat x = \varphi(E^\top e - \nu)$: the output model with the bias written negative, which is the sign the paper uses in its closed-form two-feature analysis.
- **ReLU hidden layer model.** $e = \varphi(E x)$ and $\hat x = \varphi(E^\top e + \nu)$: the same tied matrices as the ReLU output model, with an activation on the hidden layer as well, so the hidden units are neurons in a privileged basis.
- **Absolute-value model.** $h = \varphi(E^{(1)} x)$ and $\hat x = \varphi(E^{(2)} h + \nu)$: the hidden layer model with the two matrices no longer tied, whose features are zero with probability $\pi_0$ and otherwise uniform on $[-1,1]$ rather than $[0,1]$, and which is trained to compute $\hat x_i = \lvert x_i \rvert$ for every feature $i$.

The features are [[sparse independent features]]. The loss is the importance-weighted mean squared error,

$$\mathcal{L} = \sum_{i=1}^{N} \iota_i \, \mathbb{E}\bigl[ (\hat x_i - x_i)^2 \bigr],$$

the expectation taken over the distribution of the features.

```quote
Our goal is to explore whether a neural network can project a high dimensional vector into a lower dimensional vector and then recover it. [...] We will actually consider two models, which we motivate below. The first "linear model" is a well understood baseline which does not exhibit superposition. The second "ReLU output model" is a very simple model which does exhibit superposition. The two models vary only in the final activation function.
```

> [!notation]
> - $\nu$ — the output bias vector of the model.
> - $N$ — the number of features.
> - $E$ — the feature embedding matrix; its column $E_{\cdot,i}$ is the direction of feature $i$.
> - $e$ — the embedding of the feature vector in the ReLU output model, $e = Ex$.
> - $\hat x$ — the reconstruction of the feature vector produced by the model.
> - $h$ — the hidden-layer activation of the absolute-value model, after its ReLU.

## Remarks

The source writes `W` for the embedding matrix, `b` for the bias, `S` for the sparsity and `I_i` for the importances; this note keeps the source's embedding symbol as $E$, writes the bias as $\nu$ and writes $\pi_0$ and $\iota_i$, because `b` is a bias vector of a layer, `S` is the training sample and `I` the identity in this wiki's notation. The source motivates the tied read-out: taking the transpose of the embedding avoids any ambiguity about which direction in the hidden space corresponds to which feature, and "seems relatively mathematically principled, and empirically works" ("Why these models?", "Experiment Setup"). The bias lets the model set a feature it does not represent to its expected value, and a negative bias lets it discard small positive interference ("Why these models?"). The variants that differ only in the output activation are the point of the definition: the linear model and the ReLU output model "vary only in the final activation function", and that one activation is what makes superposition occur or not.

The absolute-value model is the only variant whose target is not the input itself, and the only one with untied input and output matrices, so the embedding of one variant is not the transpose of the read-out of another. In the ReLU hidden layer model the hidden activation gives the basis a privileged status: the hidden units are neurons, and the matrix connects features to them. In every other variant the basis is not privileged: rotating the hidden space by an orthogonal matrix and compensating in the read-out gives an identical model, so the geometry of the feature directions can be studied on its own.