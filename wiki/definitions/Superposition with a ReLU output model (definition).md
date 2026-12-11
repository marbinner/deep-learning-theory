---
type: definition
kind: object
summary: "The ReLU output model of the toy model of superposition: embedding by a free matrix, read-out by its transpose, rectified activation with a bias."
axis: architecture
source: "[[elhage2022superposition]]"
locator: "Experiment Setup: The Model"
models: ["[[Toy model of superposition]]"]
review: draft
---

The **ReLU output model** is the model of the [[Toy model of superposition|toy model of superposition]] with a rectified activation at the output. It embeds the feature vector $x \in \mathbb{R}^N$ by $e = E x$, with a free embedding matrix $E \in \mathbb{R}^{m \times N}$, and reconstructs it by

$$\hat x = \varphi(E^\top e + \nu) = \varphi(E^\top E x + \nu),$$

where $\varphi$ is the [[Rectified linear activation|rectified]] activation, applied entrywise, and $\nu \in \mathbb{R}^N$ is the bias vector. The read-out is the transpose of the embedding, so the direction in the hidden space that represents feature $i$ is the column $E_{\cdot,i}$ of the embedding, and the same matrix does both maps. The model has $m$ dimensions and $N$ free feature directions, and in the case of interest $N > m$.

```quote
The second "ReLU output model" is a very simple model which does exhibit superposition. The two models vary only in the final activation function. [...] To recover the original vector, we'll use the transpose of the same matrix. This has the advantage of avoiding any ambiguity regarding what direction in the lower-dimensional space really corresponds to a feature.
```

> [!notation]
> - $N$ — the number of features.
> - $E$ — the feature embedding matrix; its column $E_{\cdot,i}$ is the direction of feature $i$.
> - $e$ — the embedding of the feature vector in the ReLU output model, $e = Ex$.
> - $\hat x$ — the reconstruction of the feature vector produced by the model.
> - $\nu$ — the output bias vector of the model.

## Remarks

The source writes `W` for the embedding matrix and `b` for the bias; this note keeps `W` as $E$ and writes the bias as $\nu$, because the wiki uses `W` for the weight matrix of a layer and `b` for a layer's bias. The source motivates the tied read-out: taking the transpose of the embedding avoids any ambiguity about which direction in the hidden space corresponds to which feature, and "seems relatively mathematically principled, and empirically works" ("Why these models?", "Experiment Setup"). The bias lets the model set a feature it does not represent to its expected value, and a negative bias lets it discard small positive interference ("Why these models?"). In the phase-change experiment the source writes the bias with a minus sign, $\hat x = \varphi(E^\top e - \nu)$; the sign is a convention of that section. The linear model of the same setting is this model without the activation, $\hat x = E^\top e$; the two "vary only in the final activation function", and that activation is what makes superposition occur or not.