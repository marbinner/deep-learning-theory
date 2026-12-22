---
type: paper
title: "Logit Attenuating Weight Normalization"
authors: [Aman Gupta, Rohan Ramanath, Jun Shi, Anika Ramachandran, Sirou Zhou, Mingzhou Zhou, S. Sathiya Keerthi]
year: 2021
venue: arXiv preprint
arxiv: "2108.05839"
summary: Argues that growing weights and logits flatten the cross-entropy loss and stop a network from leaving solutions that generalize poorly, and proposes to hold the norms of the layers fixed after a first phase of free training.
review: draft
---

## What it shows

- When the weights of the last homogeneous layers grow, the logits grow with them and the losses of most examples become very small. The gradient, the noise of the gradient and the curvature become small too, and the network has difficulty in leaving a solution that generalizes poorly. The paper calls this loss flattening (Section 2.2). It is an argument in words with experiments, and not a bound on the time.
- With the norm of each layer held at a constant, the same is expected when the constants are large, and small constants make training difficult for another reason, so a value in between is best (Section 2.3).
- A method that trains freely at first and then holds the norms improves the test performance of adaptive optimizers on image classification and recommendation (Abstract).
