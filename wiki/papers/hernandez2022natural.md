---
type: paper
title: "Natural Language Descriptions of Deep Visual Features"
authors: [Evan Hernandez, Sarah Schwettmann, David Bau, Teona Bagashvili, Antonio Torralba, Jacob Andreas]
year: 2022
venue: "International Conference on Learning Representations (ICLR), 2022"
arxiv: "2201.11114"
summary: Labels neurons of vision models with open-ended descriptions by maximizing pointwise mutual information with the regions the neuron activates on, and finds high agreement with human annotations across architectures.
review: draft
---

## What it shows

- Introduces milan (mutual-information-guided linguistic annotation of neurons), a procedure that represents a neuron by the image regions in which it is active and searches, by beam search over high-probability captions reranked by a weighted pointwise mutual information, for a natural-language description maximizing that objective between the description and the exemplar set, with the description and region distributions learned from a new dataset of human annotations (milannotations).
- Finds that the generated descriptions obtain high agreement with human-generated feature descriptions across a diverse set of model architectures and tasks, and higher agreement than the NetDissect and Compositional Explanations baselines on held-out networks; the cross-architecture experiments train on AlexNet and test on ResNet and on CNN and test on ViT, which are separate from the four networks of Table 2.
- Applies the descriptions to three tasks: analyzing which neuron classes encode attributes, categories and relations; auditing models trained on anonymized data for faces; and removing neurons sensitive to spurious text correlations to improve robustness.
- Shows that the procedure is modular and to a limited extent task-agnostic, and that it can label neurons of a network trained on data that differs systematically from the annotation data.

## Limits

The descriptions are of neurons of image classifiers and vision models, over image patches, and the paper focuses on the visual domain. The quality of a description is measured by agreement with human annotations, and failure modes include semantic errors, such as missing the cupcakes in a "dog faces and cupcakes" neuron. The search is a beam search over captions, reranked by a weighted pointwise mutual information with $\lambda = 0.2$ and a beam of 50, over captions drawn from the description distribution learned from the annotation dataset.
