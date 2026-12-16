---
type: paper
title: "Compositional Generalization from First Principles"
authors: [Thaddäus Wiedemer, Prasanna Mayilvahanan, Matthias Bethge, Wieland Brendel]
year: 2023
venue: "arXiv preprint"
arxiv: "2307.05596"
doi:
summary: "Formulates compositional generalization as a support condition on the data-generating process and proves sufficient conditions on the training support and composition function for generalization to the product test distribution."
review: draft
---

## What it shows

- Models the data-generating process as a composition of component functions joined by a composition function, and defines compositional generalization as agreement on a test distribution that combines components seen in training (Section 3.1–3.2, Definitions 1–2).
- Compositional support requires the training and test distributions to have the same marginal support for every component (Definition 2); sufficient support requires the support to lie in an open set and, for every component latent value, a finite set of training points with that value at which the summed derivative of the composition function has full rank (Definition 3).
- Theorem 1: if two functions share the composition function and component dimensions, the training distribution has compositional and sufficient support, the functions are differentiable and satisfy the stated regularity conditions, and their component representations agree at an initial point in the training support (assumption A4), then agreement on the training distribution implies agreement on the test distribution (Section 3.3).
- Experiments on two-sprite images: a compositional model generalizes from an orthogonal-support training set to the full latent product while a parameter-matched monolithic model does not; a compositional model still generalizes when the support is a wide diagonal (Table 1, #3–8). Gaps in the support cause failure exactly where the gap is (Table 1, #9), and a narrower diagonal that always occludes part of a component causes a large drop (Table 1, #10). An alpha-compositing model violates sufficient support yet still generalizes, so the conditions are sufficient and not necessary (Table 1, #11).

## Limits

The theorem assumes the composition function is known and shared by the true and learned models, works with differentiable component functions and a continuous latent space, and is stated in the infinite-data limit at the level of exact agreement on the training distribution. The experiments are the source's two-sprite rendering task with a small number of latent factors. The paper states that its sufficient conditions may be loosened and that inductive biases could permit generalization with gaps in the support.
