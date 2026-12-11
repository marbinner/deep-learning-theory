---
type: conjecture
summary: Deep learning may implement a generalized renormalization-group-like scheme whose layers successively coarse-grain the data and learn its relevant features.
status: open
provenance: published
source: "[[mehta2014exact]]"
locator: "Section V"
frameworks: ["[[Renormalization group and deep learning]]"]
about: ["[[Renormalization group and deep learning]]"]
review: draft
---

A deep network trained on structured data may implement a generalized renormalization group: its layers may compute successive coarse-graining transformations of the data distribution, so that the features a layer represents are the relevant variables of the layer below and the irrelevant ones are integrated out. The conjecture is that deep networks beyond the restricted Boltzmann machines for which the mapping is exact may implement such a scheme to learn important features from data.

```quote
Here, we have demonstrated that there is a one-to-one mapping between RBM-based Deep Neural Networks and the variational renormalization group. We illustrated this mapping by analytically constructing a DNN for the 1D Ising model and numerically examining the 2D Ising model. Surprisingly, we found that these DNNs self organize to implement a coarse-graining procedure reminiscent of Kadanoff block renormalization. This suggests that deep learning may be implementing a generalized RG-like scheme to learn important features from data.
```

## Remarks

- The exact mapping of [[The variational renormalization group transformation is a restricted Boltzmann machine energy]] holds for every restricted Boltzmann machine, and [[Decimation in the one-dimensional Ising model is a layer of a deep network]] realizes one renormalization step exactly as a layer of the one-dimensional case.
- Mehta and Schwab report that a four-layer restricted-Boltzmann-machine network trained on the two-dimensional Ising model develops local receptive fields whose characteristic size grows with the layer, which is the behavior that suggested the conjecture ([[A trained RBM network on the two-dimensional Ising model develops block-spin receptive fields]]).
- The evidence does not reach networks whose units are not binary or whose layers are not Boltzmann machines, and no renormalization-group flow of couplings is measured in a trained network. The conjecture is open in that sense.
- The source states the suggestion, not a precise conjecture: it says that deep learning "may be implementing" such a scheme. The wording of the first paragraph is this note's formulation of that suggestion, and it is kept as close to the source as the sentence allows.
- The conjecture names no model system or architecture because it is about deep networks in general, for which the wiki has no single page; the pages it bears on are named in `about`.
