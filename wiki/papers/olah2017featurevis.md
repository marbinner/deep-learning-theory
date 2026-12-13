---
type: paper
aliases: ["Olah et al. 2017: Feature Visualization"]
title: "Feature Visualization (Distill 2017)"
authors: [Chris Olah, Alexander Mordvintsev, Ludwig Schubert]
year: 2017
venue: "Distill, volume 2, issue 11, article e7"
doi: "10.23915/distill.00007"
url: "https://distill.pub/2017/feature-visualization/"
summary: "A guide to visualizing what a convolutional network looks for by optimizing inputs: the objectives, the priors that regularize them, the high-frequency artefacts of unconstrained optimization, and the limits of what the examples show."
review: draft
---

The paper introduced feature visualization, whose name is the paper's title. A note's name and title are unique in the wiki, and the concept page that the hub [[Interpretability]] plans is called [[Feature visualization]], so this note's title carries the venue; the record of its DOI keeps the paper's own title, "Feature Visualization".

## What it shows

- Distinguishes feature visualization, generating examples that show what a network is looking for, from attribution, studying which part of an example causes the network to activate (Figure "FV vs attribution").
- States the objective options: a neuron, a channel, a whole layer (the DeepDream objective), class logits before the softmax or class probabilities after it, and reports from their experience that optimizing pre-softmax logits produces images of better visual quality than optimizing the softmax probabilities ("Optimization Objectives").
- Argues that optimizing an input separates the things causing behaviour from things that merely correlate with the causes, in contrast to dataset examples, and that optimization also allows controlled questions a fixed dataset cannot answer ("Why visualize by optimization?").
- Reports that unconstrained optimization produces high-frequency patterns the paper calls "the images kind of cheating", closely related to adversarial examples, and that strided convolutions and pooling create these patterns in the gradient ("The Enemy of Feature Visualization").
- Reviews regularization as a spectrum from no regularization, where one ends up with adversarial examples, to searching the dataset, with learned priors in between, and reports that a strong learned prior produces the most photorealistic visualizations but may leave it unclear what came from the model being visualized and what came from the prior ("The Spectrum of Regularization", "Learned priors").
- Reports that diversity matters: optimization can show only one facet of a feature, and a neuron that responds to two types of animal faces and also to car bodies is an example that suggests neurons are not necessarily the right semantic units ("Diversity").