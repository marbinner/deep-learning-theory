---
type: paper
title: "Pruning Neural Networks at Initialization: Why are We Missing the Mark?"
authors: [Jonathan Frankle, Gintare Karolina Dziugaite, Daniel M. Roy, Michael Carbin]
year: 2021
venue: International Conference on Learning Representations (ICLR) 2021
arxiv: "2009.08576"
summary: Compares SNIP, GraSP, SynFlow and magnitude pruning at initialization on vision networks, finds them below magnitude pruning after training, and shows their masks can be shuffled within a layer or reinitialized without loss.
review: draft
---

## What it shows

- Benchmarks SNIP, GraSP, SynFlow and magnitude pruning at initialization against random pruning and magnitude pruning after training on ResNet-20 and VGG-16 for CIFAR-10, ResNet-18 for TinyImageNet, and ResNet-50 for ImageNet.
- Finds that all four methods outperform random pruning at some sparsities, that no single method is best in every setting, and that all of them reach lower accuracy than magnitude pruning after training.
- Finds that randomly shuffling each method's pruning mask within each layer, or sampling new initial values for the kept weights, preserves or improves accuracy at initialization, while both ablations lower the accuracy of magnitude pruning after training.
- Finds that inverting the score, so that the most important weights are removed, lowers accuracy for magnitude, SNIP and SynFlow but leaves GraSP's accuracy unchanged.
- Finds that using SNIP, SynFlow and magnitude to prune after initialization raises their accuracy and makes them sensitive to the two ablations, so that the behaviour is specific to pruning at initialization.
- Reports that SynFlow prunes entire neurons (convolutional channels) at a higher rate than the other methods, a failure it calls neuron collapse.

## Limits

- The study covers image classification on four networks and three datasets; it does not test language models or other modalities.
- The authors do not identify a cause for why the methods fail to make useful per-weight decisions at initialization, and say that this is an open question.
- The main comparisons use one-shot pruning at initialization for SNIP, GraSP and magnitude, while SynFlow prunes iteratively over 100 iterations; Appendix G compares one-shot and iterative SNIP and finds that, at the sparsities studied, making SNIP iterative does not meaningfully alter performance.
