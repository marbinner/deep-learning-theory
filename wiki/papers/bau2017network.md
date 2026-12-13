---
type: paper
title: "Network Dissection: Quantifying Interpretability of Deep Visual Representations"
authors: [David Bau, Bolei Zhou, Aditya Khosla, Aude Oliva, Antonio Torralba]
year: 2017
venue: "IEEE Conference on Computer Vision and Pattern Recognition (CVPR) 2017"
arxiv: "1704.05796"
summary: "Scores every hidden unit of a convolutional network against the pixel-level concepts of the Broden dataset, and reports that a random rotation of the last convolutional layer of a Places-trained AlexNet loses 80% of its unique detectors."
review: draft
---

## What it shows

- Defines a framework, network dissection, that scores every convolutional unit of a network as a segmentation of each concept of the Broden dataset, a union of five densely labelled datasets, by the intersection over union between the unit's top-quantile activation map and the concept's annotation mask, with a unit counted as a detector of a concept above an IoU threshold of $0.04$ (Sections 2.1 and 2.2).
- Reports on AlexNet's conv5 trained on Places205 that a random orthogonal rotation $Q$ drawn uniformly from $SO(256)$ leaves the number of unique detectors $80\%$ smaller than before, and that the rotated representation has exactly the same discriminative power as the original, so that interpretability is neither an inevitable result of discriminative power nor a prerequisite to it (Section 3.2).
- Reports that the number of unique detectors decreases as the rotation $Q^{\alpha}$ grows from $I$ to $Q$ along the minimal geodesic between them (Section 3.2 and Figure 4).

> [!notation]
> - $Q$ — the random orthogonal rotation drawn uniformly from $SO(256)$, applied to the representation of the last convolutional layer.
> - $\alpha$ — the degree of rotation along the geodesic from the identity to $Q$, from $0$ to $1$.
- Reports that among architectures the interpretability of the last convolutional layer follows ResNet $>$ VGG $>$ GoogLeNet $>$ AlexNet, and that scene-trained networks have more detectors than object-trained ones (Section 3.4).
- Reports that batch normalization decreases interpretability significantly, while random re-initializations converge to similar levels of interpretability, and that removing dropout yields more texture detectors and fewer object detectors (Section 3.5).
- Reports that interpretability measured this way correlates positively with the discrimination ability of the highest convolutional layer on action40, but that the best discriminator on action40, ResNet152 trained on ImageNet, has fewer unique object detectors than ResNet152 trained on Places365 (Section 3.6).
- Reports a preliminary experiment that tripling the width of conv5 of Places-trained AlexNet produces many more emergent concept detectors at similar validation accuracy, and that widths of $1024$ and $2048$ do not increase the number of unique concepts further (Section 3.7).

## Limits

- The measure of interpretability is tied to Broden: a unit that detects a concept absent from the dataset does not score well (Section 2.2), and the paper notes that human annotators and the automatic method sometimes give different descriptions of the same unit (Section 3.3).
- The rotation experiment is on one representation, the conv5 layer of an AlexNet trained on Places205, and the measure of interpretability is the number of unique detectors.
- The width experiment is called preliminary by the paper, and the paper does not say which of the two explanations it favours for the plateau at width: a capacity limit of AlexNet, or a limit on the number of disentangled concepts that help the primary task (Section 3.7).