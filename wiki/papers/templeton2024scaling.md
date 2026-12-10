---
type: paper
title: "Scaling Monosemanticity: Extracting Interpretable Features from Claude 3 Sonnet"
authors: [Adly Templeton, Tom Conerly, Jonathan Marcus, Jack Lindsey, Trenton Bricken, Brian Chen, Adam Pearce, Craig Citro, Emmanuel Ameisen, Andy Jones, Hoagy Cunningham, Nicholas L Turner, Callum McDougall, Monte MacDiarmid, Alex Tamkin, Esin Durmus, Tristan Hume, Francesco Mosconi, C. Daniel Freeman, Theodore R. Sumers, Edward Rees, Joshua Batson, Adam Jermyn, Shan Carter, Chris Olah, Tom Henighan]
year: 2026
venue: "Transformer Circuits Thread; arXiv preprint"
arxiv: "2605.29358"
summary: Trains sparse autoencoders with up to 34 million features on the residual stream of Claude 3 Sonnet and finds interpretable, multilingual, multimodal and safety-relevant features that steer the model.
review: draft
---

The article was published on the Transformer Circuits Thread on 21 May 2024; the arXiv version cited here is from 28 May 2026, and its year is the one the note gives.

## What it shows

- Trains sparse autoencoders with 1, 4 and 34 million features on the middle-layer residual stream of Claude 3 Sonnet, choosing the number of features and the training steps by a scaling-law analysis.
- Reports that the learned features are interpretable and that they are significantly more interpretable than the model's MLP neurons, with 82% of a random subset of the features of the 1M autoencoder having no neuron correlated above 0.3.
- Finds features that respond to the same concept across languages and to images although the autoencoder was trained on text, and that generalize between concrete instances and abstract discussions of a concept.
- Reports feature splitting: a San Francisco feature of the 1M autoencoder splits into two features in the 4M and eleven in the 34M autoencoder.
- Shows that clamping a feature to a high or low value steers the model's behaviour consistently with the feature's interpretation, including for features related to deception, sycophancy, bias and dangerous content.

## Limits

The model is proprietary, and the paper does not report its size, the text the autoencoders are trained on, or the units of some plots. The paper says that its suite of features is incomplete, that the 34M autoencoder has about 12 million alive features and still finds features for only about 60% of the London boroughs, and that it lacks a rigorous method for deciding whether a feature faithfully captures the model's computation. It cautions that the existence of safety-relevant features does not show that they are useful for safety.