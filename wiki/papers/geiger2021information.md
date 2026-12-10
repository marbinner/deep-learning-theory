---
type: paper
title: "On Information Plane Analyses of Neural Network Classifiers -- A Review"
authors: [Bernhard C. Geiger]
year: 2021
venue: "IEEE Transactions on Neural Networks and Learning Systems 33(12):7039-7051"
arxiv: "2003.09671"
doi: "10.1109/TNNLS.2021.3089037"
summary: "Reviews information-plane analyses of neural network classifiers and argues that compression seen in the plane is often geometric rather than information-theoretic, and that its link to generalization is not established."
review: draft
---

## What it shows

- Surveys the literature on information-plane analyses and finds the empirical evidence both supporting and conflicting: compression is less common than expected, and evidence for a causal link between compression and generalization is weaker than the evidence against it (Abstract; Section I; Table I).
- Explains why the mutual information between a continuous input and a deterministic hidden layer is infinite or equal to the entropy of the empirical input distribution, so that estimates from binning, kernel density or added noise measure the geometry of the latent representation rather than the information-theoretic quantity (Section II).
- Argues that the data processing inequality need not hold for estimates of mutual information, even in feed-forward networks, and observes that compression is seen with saturating tanh activations but often not with ReLU activations (Section III; Section V-B).
- Concludes that compression in the information plane is often compatible with geometric compression of the latent space, and that the requirement that a representation be a minimal sufficient statistic appears unnecessary (Section VI).

## Limits

- This is a review, not a new experiment: its conclusions synthesize the estimators and results of the papers it surveys, and the paper says estimates obtained with different estimators are not directly comparable (Section II).
- Its claims about individual studies are reports of those studies, and the review itself does not establish a new information-theoretic theorem about training.