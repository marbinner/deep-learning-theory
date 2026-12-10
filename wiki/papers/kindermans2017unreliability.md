---
type: paper
title: "The (Un)reliability of saliency methods"
authors: [Pieter-Jan Kindermans, Sara Hooker, Julius Adebayo, Maximilian Alber, Kristof T. Schütt, Sven Dähne, Dumitru Erhan, Been Kim]
year: 2019
venue: "Explainable AI: Interpreting, Explaining and Visualizing Deep Learning, Lecture Notes in Computer Science, Springer"
arxiv: "1711.00867"
summary: Shows that a constant shift of the input, which a compensating bias change leaves the prediction invariant to, changes the attributions of several saliency methods, and states input invariance as a requirement.
review: draft
---

## What it shows

- A network trained on inputs shifted by a constant vector, with the first-layer biases shifted to compensate, computes the same function as the original network; the paper constructs the pair and checks that the gradient with respect to the input is unchanged (Section 2).
- Input invariance is the requirement that a saliency method mirror the sensitivity of the model to transformations of the input (Section 1). A method that satisfies it gives the same map for the two networks.
- Raw gradients, PatternNet and Guided BackProp give identical maps for the two networks on MNIST, and gradient-times-input does not: multiplying by the input carries the shift into the attribution (Sections 3.2 and 3.3.1).
- Integrated gradients and Deep Taylor decomposition satisfy input invariance only for some reference points: a black-image reference gives the same map under the shift, a zero-vector reference does not (Section 3.3.2).
- SmoothGrad inherits the invariance of the method it wraps (Section 3.4).
- A hand-drawn image can be added to every input, within a small range, so that the attribution of an MNIST prediction shows the added image for every method tried except PatternAttribution (Section 4, Figure 6).

## Limits

- The experiments use one small network: a three-layer MLP with 1024 ReLU units per layer, trained on MNIST for 10 epochs with mini-batch SGD, at 98.3% accuracy.
- The treatment of input invariance covers one transformation, a constant shift of the input, and the paper says that it does not establish reliability for other transformations.
- The proposed remedy, normalizing the data before attribution, is shown to work for this transformation only, and the paper calls the choice of a reference point a question for further research.
- The published version is a chapter in Explainable AI: Interpreting, Explaining and Visualizing Deep Learning (Lecture Notes in Computer Science, Springer, 2019); the version read is the arXiv preprint of 2017, whose text the quotes follow.
