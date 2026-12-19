---
type: paper
title: "Explaining Explainability: Recommendations for Effective Use of Concept Activation Vectors"
authors: [Angus Nicolson, Lisa Schut, J. Alison Noble, Yarin Gal]
year: 2024
venue: "Transactions on Machine Learning Research (reviewed on OpenReview, https://openreview.net/forum?id=7CUluLpLxV)"
arxiv: "2404.03713"
summary: Reports that the vectors of one concept disagree across the layers of a network, that a vector of one concept separates the activations of a co-occurring one, and that the image region a probe set covers changes the scores.
review: draft
---

## What it shows

- Formalises three properties of concept activation vectors: layer consistency (a perturbation in the direction of a concept at one layer maps to the same perturbation at a later layer), entanglement (a vector found from one concept's examples also separates the activations of a related concept) and spatial dependence of the probe dataset; and reports for each a measured violation (Sections 3 and 6).
- Finds that concept vectors of one concept in different layers are not consistent: the consistency error of the vectors found by the standard method is nonzero, above the error of the vectors projected from one layer to the next and above the error of random directions, so a concept's vector in one layer does not carry the same effect on the output as in another (Section 6.1, Figure 3).
- Finds that in a ResNet-50 trained on ImageNet the striped concept gives contradictory TCAV scores across layers, with `layer4.1` suggesting that stripes raise the likelihood of the tiger and leopard classes while earlier layers show no sensitivity, and reports a layer consistency score of $0.868$ over a selection of $6$ classes and $16$ concepts, with $2.1\%$ of scores equal to $0$ and $14\%$ at most $0.5$ (Section 6.1, Figure 5(c)).
- Finds that two concepts which only ever co-occur in the training data of the synthetic Elements dataset have vectors whose cosine similarity approaches the similarity of a concept with itself, and that in a variant where only triangles are red, the red concept gets a misleadingly high TCAV score for the striped-triangle class although none of the $2{,}374$ striped-triangle test images is misclassified (Section 6.2, Figures 4 and 5(a)).

## Limits

The experiments are on three data sets and the models trained on them — natural images of ImageNet, skin lesions of ISIC 2019, and Elements, a synthetic dataset of the paper's own with a known relation between concepts and classes — with concept vectors found by the standard TCAV method. The paper measures consistency by a consistency error between layers, which depends on how the perturbation is scaled: the authors scale both vectors so that the perturbed activation stays in distribution (Section 6.1, Appendix 12.1). The layer consistency score is the paper's own metric, and it says how much the significant TCAV scores of one concept agree in sign across the layers tested, not how large the effect on the output is. The paper states that in practice it is unclear which layers to choose, and that different layers may represent different aspects of the same concept. The venue is the one the arXiv page gives as the journal reference of the paper's latest version: accepted by Transactions on Machine Learning Research in February 2025, and reviewed on OpenReview.