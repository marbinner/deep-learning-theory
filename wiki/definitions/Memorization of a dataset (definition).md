---
type: definition
kind: property
summary: A learning algorithm memorizes a dataset if it can fit any arbitrary labelling of its feature vectors.
source: "[[rajput2021]]"
locator: "Definition 1"
about: ["[[Memorization capacity]]"]
review: draft
---

A learning algorithm **memorizes** a dataset of feature vectors $x_1, \dots, x_n$ if for every labelling $y_1, \dots, y_n$ of them there is a model that the algorithm can output which agrees with the labelling at every input:

$$f(x_i) = y_i \quad \text{for every } i = 1, \dots, n .$$

The labelling is arbitrary: it need not come from any function of the inputs. For a neural network, the algorithm is the training procedure and the model is the network it outputs; a network **memorizes** the dataset if for every labelling there is a setting of its weights and biases that fits it.

> [!notation]
> - $\mathcal{A}$ — a learning algorithm: a model together with a training procedure.

```quote
A learning algorithm ${\mathcal{A}}$ can memorize a dataset of feature vectors ${\mathcal{D}}=\{{\bm{x}}_{i}\}_{i=1}^{n}$ if for any arbitrary labeling $\{y_{i}\}_{i=1}^{n}$ of the dataset, the algorithm can output a model $f$ such that $\forall i\in[n]:f({\bm{x}}_{i})=y_{i}$.
```

## Remarks

- Memorization is a property of the algorithm and the dataset, not of the labels alone: it says that every labelling is reachable, including the random ones that carry no signal. A network that memorizes its training set can fit [[Memorization of random labels]].
- The definition is about what the algorithm can output, not about what it does output on a particular run, and not about how well the output predicts on inputs outside the dataset.
- [[zhang2017understanding]] use the same idea when they say a network can represent any function of a sample; see [[Two-layer ReLU networks can represent any labelling of a finite sample]].
