---
type: definition
kind: property
summary: A generative model memorizes its training set when the samples it generates reproduce training examples rather than new draws from the underlying distribution.
source: "[[kadkhodaie2024generalization]]"
locator: "Section 1"
review: draft
---

A generative model **memorizes its training set** when the samples it generates reproduce, or recombine pieces of, the examples it was trained on, rather than being new draws from the distribution those examples came from. Memorization is a property of the model and the training set together: the same architecture can memorize a small set and generalize from a large one.

```quote
Several recently reported results show that, when the training set is small relative to the network capacity, diffusion generative models do not approximate a continuous density, but rather memorize samples of the training set, which are then reproduced (or recombined) when generating new samples (Somepalli et al., 2023; Carlini et al., 2023).
```

## Remarks

- The property is about the samples, not about the training loss: a model can fit its training set and still generate new samples, and a model that reproduces its training set can have a low training loss.
- The source's operational measures of memorization are the gap between the training and test denoising error (Figure 1) and the cosine similarity between a generated sample and the most similar image in its own training set (Figure 2). The nearest-neighbour ratio with the $1/3$ threshold is [[Memorization ratio]], which comes from [[gu2025memorization]].
- The property is not the same as [[Memorization of a dataset (definition)|memorization of a dataset by a classifier]], which says that a model can fit an arbitrary labelling of the inputs.
