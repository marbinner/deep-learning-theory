---
type: definition
kind: quantity
summary: The effect of one training example on the loss of the model at one test example, as a function of the training example and the test example.
source: "[[hammoudeh2024training]]"
locator: "Section 3.1"
review: draft
---

**Pointwise training data influence** is a function $\mathcal{J}: \mathcal{Z} \times \mathcal{Z} \to \mathbb{R}$ that assigns to a training example $z_i$ and a test example $z_{\mathrm{te}}$ a real number $\mathcal{J}(z_i; z_{\mathrm{te}})$, the influence of $z_i$ on the model's prediction at $z_{\mathrm{te}}$. A positive value means that the training example improves the quality measure, such as the loss at the test example, and a negative value that it makes it worse. An estimate of it is written $\hat{\mathcal{J}}(z_i; z_{\mathrm{te}})$. The model architecture, the training algorithm, the whole training sample and the random seed are fixed and left out of the notation.

```quote
Positive influence entails that the training instance(s) improve some quality measure, e.g., risk ${\mathcal{L}(z_{\text{te}};\theta^{(T)})}$.
Negative influence means that the training instance(s) make the quality measure worse.
[...]
Pointwise influence is the simplest and most commonly studied definition of influence.
It quantifies how a single training instance affects a model’s prediction on a single test instance according to some quality measure (e.g., test loss).
Formally, a pointwise influence analysis method is a function ${\mathcal{I}:\mathcal{Z}\times\mathcal{Z}\rightarrow\real}$ with the pointwise influence of training instance $z_{i}$ on test instance $z_{\text{te}}$ denoted ${\mathcal{I}\left(z_{i}\mathchar 59\relax z_{\text{te}}\right)}$.
Pointwise influence estimates are denoted ${{\widehat{\mathcal{I}}\left(z_{i}\mathchar 59\relax z_{\text{te}}\right)}\in\real}$.
```

> [!notation]
> - $z$ — a training or test example: the pair $(x, y)$.
> - $z_{\mathrm{te}}$ — the test example at which a prediction is explained.
> - $\mathcal{Z}$ — the space of examples: pairs $(x, y)$ of an input and its label.
> - $\mathcal{J}$ — the pointwise influence of a training example on the prediction at a test example.
> - $\hat{\mathcal{J}}$ — an estimate of that influence.

## Remarks

- The source writes the influence as `\mathcal{I}`; this wiki writes $\mathcal{J}$ there, because it gives the letter to the [[influence of a training example on the parameters|parameter influence]] of a training example. The source also writes the pair of arguments with a comma; this note separates them with a semicolon.
- The source notes that the model, the algorithm, the full training sample and the random seed all affect an influence, and treats them as fixed.
- Which quantity counts as "the prediction" and which as "the quality measure" is part of the method: the [[Influence function estimate of leave-one-out influence|influence function estimate]] takes the loss at the test example, and a Shapley value average takes a value of the model trained on a subset.
- The definition covers a single training example and a single test example. A group of training examples or a set of test examples has its own influence, which the [[hammoudeh2024training|survey]] describes.