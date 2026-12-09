---
type: definition
kind: object
aliases: [Effective capacity, EC]
summary: "The set of functions a learning algorithm can reach on some dataset: the model together with its training procedure, seen as one object."
source: "[[arpit2017closer]]"
locator: "Section 1"
about: ["[[Generalization puzzle]]"]
review: draft
---

The **effective capacity of a learning algorithm** $\mathcal{A}$ is the set of functions that the algorithm can reach on some dataset,

$$\mathrm{EC}(\mathcal{A}) = \left\{ h \mid \exists\, D \text{ such that } h \in \mathcal{A}(D) \right\},$$

where $\mathcal{A}(D)$ is the set of hypotheses that the algorithm returns when it is run on the dataset $D$. A learning algorithm is the model together with its training procedure: the architecture, the optimizer, the learning rate, the number of epochs. Because the algorithm can be stochastic, $\mathcal{A}(D)$ is a set.

```quote
Formally, using set-builder notation:

$$\mathrm{EC}(\mathcal{A})=\{h\mid\exists\mathcal{D}\text{ such that }h\in\mathcal{A}(\mathcal{D})\}$$

where $\mathcal{A}(\mathcal{D})$ represents the set of hypotheses that is reachable by $\mathcal{A}$ on a dataset $\mathcal{D}$ [...] Since $\mathcal{A}$ can be stochastic, $\mathcal{A}(\mathcal{D})$ is a set.
```

> [!notation]
> - $\mathcal{A}(D)$ — the set of hypotheses the algorithm $\mathcal{A}$ returns when run on the dataset $D$.
> - $h$ — a hypothesis: a function from inputs to predictions.
> - $D$ — a dataset: a set of labelled examples.
> - $\mathrm{EC}$ — the effective capacity: the union of $\mathcal{A}(D)$ over all datasets $D$.

## Remarks

- The definition answers the question that representational capacity leaves open: the set of functions a network can express with some value of its parameters says nothing about which of them gradient-based training reaches. The source introduces it for this reason and writes the algorithm's specification as, for example, "train the LeNet architecture for 100 epochs using stochastic gradient descent with a learning rate of 0.01" (Section 1). The source writes the dataset as `\mathcal{D}`; this wiki writes datasets $D$.
- The effective capacity of a deep network is large enough to contain functions that fit a random labelling of the training data: the randomization tests of [[zhang2017understanding]] show that standard networks reach zero training error on random labels, so the algorithm can reach such a function. See [[Generalization puzzle]] and [[Memorization of random labels]].
- The definition quantifies over datasets, so it says nothing about how the algorithm behaves on the dataset at hand. [[arpit2017closer]] report that the degree of memorization depends on the data as well as on the architecture and the optimizer, and suggest a data-dependent understanding of capacity as a research goal (Section 7).
