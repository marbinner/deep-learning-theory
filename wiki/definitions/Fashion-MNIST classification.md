---
type: definition
kind: object
summary: The classification task on the Fashion-MNIST dataset, in which an image is assigned its class from the labels of the dataset.
axis: [data, target]
source: "[[jastrzebski2018three]]"
locator: "Section 3.2"
review: draft
---

**Fashion-MNIST classification** is the task of assigning to an image of the Fashion-MNIST dataset its class among the labels of the dataset. The experiments of [[jastrzebski2018three]] train 4-layer batch-normalized ReLU networks on it and measure their accuracy.

```quote
We trained a series of 4-layer batch-normalized ReLU MLPs on Fashion-MNIST Xiao et al. (2017) with different $\eta,S$ [...] Models reaching an accuracy of approximately $100\%$ on the training set were selected.
```

## Remarks

- The note describes the task as the experiments of the source use it, and not the construction of the dataset.
- The task fixes both the data and the target, because the labels are part of the dataset: an input is an image and its label is one of the classes.
