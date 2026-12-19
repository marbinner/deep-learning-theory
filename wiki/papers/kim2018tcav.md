---
type: paper
title: "Interpretability Beyond Feature Attribution: Quantitative Testing with Concept Activation Vectors (TCAV)"
authors: [Been Kim, Martin Wattenberg, Justin Gilmer, Carrie Cai, James Wexler, Fernanda Viégas, Rory Sayres]
year: 2018
venue: "International Conference on Machine Learning (ICML) 2018"
arxiv: "1711.11279"
summary: Introduces concept activation vectors, the normal of a hyperplane that separates the activations of examples of a concept from those of random examples, and TCAV, a test of whether a class's output rises along that direction.
review: draft
---

## What it shows

- Defines a concept activation vector as the normal to the hyperplane of a binary linear classifier trained on the activations of layer $l$ to separate a positive set of examples of a concept from a negative set of random examples, and defines the conceptual sensitivity of a class to a concept as the directional derivative of the class logit along the vector (Sections 3.2 and 3.3).
- Defines the TCAV score of a concept for a class as the fraction of the class's inputs whose activation is positively influenced by the concept, and tests it against concept activation vectors learned from random example sets by a two-sided t-test over typically 500 training runs, with a Bonferroni correction (Sections 3.4 and 3.5).
- Reports that on GoogleNet and Inception V3 the red concept comes out important for fire engines and the striped concept for zebras, and that the significance test against concept activation vectors learned from random example sets removes spurious vectors, leaving striped as the most important concept for the zebra classes (Sections 4.2.1 and 3.5).
- Reports that the concept's score changes with the layer of the network: the race concept shows a stronger signal closer to the final prediction layer, while the texture concept influences the score in earlier layers, and that semantically related concepts often give vectors far from orthogonal, which motivates the paper's relative concept activation vector, found from two concepts' example sets against each other (Sections 3.6 and 4.2.1).
- Reports on a synthetic dataset with an approximated ground truth that the TCAV score mirrors the concept the network attended to, while in a 50-person experiment saliency maps communicated which of two concepts mattered more only 52% of the time, and applies the method to a diabetic retinopathy model, where a high score for a concept diagnostic of a higher level agrees with a model error that over-predicts the mild level (Sections 4.3 and 4.4).

## Limits

The experiments are on image classifiers — GoogleNet and Inception V3 trained on ImageNet and a diabetic retinopathy model — with concepts given by small hand-collected example sets, typically 30 images found by a search engine. The conceptual sensitivity is a directional derivative of the logit along the vector, taken in the limit of a small step, so it measures the output's response to an infinitesimal move along the direction and not to a change of the input. The paper's own validation is that the vectors sort images and maximally activating patterns in a way the analyst can inspect, and that the significance test against random vectors removes some spurious ones; it does not compare the score with an intervention on the model's computation. The paper reports that a concept's vectors in different layers can give different scores, and leaves the choice of layer to the analyst.