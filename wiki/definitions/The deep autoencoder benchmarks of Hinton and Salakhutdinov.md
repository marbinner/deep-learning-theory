---
type: definition
kind: object
summary: Three deep-autoencoder optimization problems on MNIST, CURVES and FACES, whose architectures and datasets are those of Hinton and Salakhutdinov 2006.
axis: data
source: "[[martens2015optimizing]]"
locator: "Section 13"
review: draft
---

**The deep autoencoder benchmarks of Hinton and Salakhutdinov** are three optimization problems in which a deep autoencoder is trained to reconstruct its input: one on MNIST, one on the CURVES dataset and one on the FACES dataset, with the network architectures and datasets described by [[hintonsalakhutdinov|Hinton and Salakhutdinov (2006)]].

```quote
To investigate the practical performance of K-FAC we applied it to the 3 deep autoencoder optimization problems from Hinton and Salakhutdinov (2006), which use the “MNIST”, “CURVES”, and “FACES” datasets respectively (see Hinton and Salakhutdinov (2006) for a complete description of the network architectures and datasets).
```

## Remarks

- The source does not reproduce the data or the architectures; it points to [[hintonsalakhutdinov|Hinton and Salakhutdinov (2006)]] for both.
- The three problems are used as a standard benchmark for optimization methods in the papers the source cites, and the source compares methods on the training reconstruction error rather than on held-out error.