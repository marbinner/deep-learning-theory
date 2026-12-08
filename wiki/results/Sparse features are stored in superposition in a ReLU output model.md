---
type: result
summary: In a ReLU output autoencoder trained on sparse independent features, increasing sparsity makes the model store more features than dimensions by making their directions non-orthogonal.
rigor: empirical
provenance: published
source: "[[elhage2022superposition]]"
locator: "Demonstrating Superposition, Basic Results"
assumes: ["[[Sparse independent features]]"]
uses: ["[[Superposition (definition)]]"]
about: ["[[Superposition]]"]
review: draft
---

Consider the ReLU output model. A [[Superposition (definition)|linear representation]] with embedding matrix $E \in \mathbb{R}^{m \times N}$ embeds the feature vector $x$ as $e = Ex$ and reconstructs it as

$$\hat x = \varphi(E^\top e + \nu) = \varphi(E^\top E x + \nu),$$

where $\varphi$ is the ReLU activation, applied entrywise, and $\nu \in \mathbb{R}^N$ is a bias vector. The model is trained on [[sparse independent features]] to minimize the importance-weighted mean squared error $\mathcal{L} = \sum_{i=1}^{N} \iota_i \mathbb{E}[(\hat x_i - x_i)^2]$.

In the paper's experiment $N = 20$, $m = 5$ and $\iota_i = 0.7^i$. With dense features ($\pi_0 = 0$) the model represents the five most important features with orthogonal directions, as a linear model does. As the probability $\pi_0$ that a feature is zero increases, the model represents more than five features by making their directions non-orthogonal. The first such configuration is an antipodal pair, in which one feature's direction is the negative of another's; the model gradually moves to other configurations as it represents more features. The paper reports qualitatively similar results for $N = 80$, $m = 20$ and $\iota_i = 0.9^i$.

> [!notation]
> - $e$ — the embedding of the feature vector in the ReLU output model, $e = Ex$.
> - $\hat x$ — the reconstruction of the feature vector produced by the model.
> - $\nu$ — the output bias vector of the model.

## Method

The input features are drawn from the distribution of [[sparse independent features]] with equal sparsity and the given importances. The paper trains several ReLU output models at different sparsity levels and visualizes the trained embedding, for example through the matrix $E^\top E$ and the norm of each embedding vector. The text gives the data distribution and the model, but not the optimizer or the number of training steps for these experiments.

## Remarks

The linear model, which omits the output activation, learns the principal components and does not represent more than $m$ features in the paper's experiments. The ReLU changes the solution because it filters negative interference, and because a negative bias can convert small positive interference into negative interference.
