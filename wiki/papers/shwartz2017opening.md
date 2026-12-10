---
type: paper
title: "Opening the Black Box of Deep Neural Networks via Information"
authors: [Ravid Shwartz-Ziv, Naftali Tishby]
year: 2017
venue: "arXiv preprint"
arxiv: "1703.00810"
summary: "Trains small feed-forward networks and tracks the mutual information of every layer with the input and the label, reporting a short fitting phase followed by a long compression phase."
review: draft
---

## What it shows

- In fully connected networks with tanh units, trained by stochastic gradient descent on cross-entropy with no explicit regularization, the layers follow two phases in the information plane: a fitting phase in which the information about the label grows, and a longer compression phase in which the information about the input falls (Section 3.4).
- The transition between the phases coincides with a change of the stochastic gradients from a drift with large mean to a diffusion with large fluctuations (Section 3.5).
- The converged layers lie close to the information bottleneck curve and their encoder and decoder distributions satisfy the self-consistent equations within numerical precision (Section 3.8).
- Adds hidden layers reduces the number of epochs needed for the layers to compress and reach good label information (Sections 3.6 and 3.7).

## Limits

- The experiments use a synthetic binary task with 12 binary inputs (4096 patterns), small networks of widths 12-10-7-5-4-3-2, and mutual information estimated by binning the activations of each layer into 30 intervals (Sections 3.1 and 3.2). The authors write that the two-phase behaviour "should be verified on larger problems" (Section 3.4).
- The label rule is deliberately noisy, the probability of a label one being a sigmoid of a real-valued function, so the setting is not one in which the label is a deterministic function of the input (Section 3.1).