---
type: paper
title: "Eigenvalues of the Hessian in Deep Learning: Singularity and Beyond"
authors: [Levent Sagun, Leon Bottou, Yann LeCun]
year: 2016
venue: "arXiv preprint, arXiv:1611.07476, second version 2017"
arxiv: "1611.07476"
doi: 10.48550/arXiv.1611.07476
summary: Reports on small networks that the eigenvalue distribution of the loss Hessian splits into a bulk concentrated near zero and a few edges scattered away from it, the bulk tracking over-parameterization and the edges the data.
review: draft
---

## What it shows

- On small networks the eigenvalue distribution of the Hessian of the loss is composed of two parts: a bulk concentrated around zero, and edges scattered away from zero ([[Hessian spectrum]]).
- The paper presents empirical evidence that the bulk indicates how over-parameterized the system is, and that the edges depend on the input data.
- On two Gaussian blobs in the plane, increasing the network from 18 to 434 parameters adds only to the concentration of eigenvalues at and around zero, and leaves the two isolated eigenvalues alone; the same discrete part appears with the mean square loss and not only with the negative log-likelihood.
- The training procedure itself concentrates eigenvalues at zero: the paper computes the full Hessian periodically through training and plots the profile as it changes.
- The Hessian is examined both before training and after training, and the top eigenvalues are seen to fluctuate over 5,000 random initializations of the same system.

## Limits

- The measurements are on small networks; the paper is a short report of an empirical study, and gives no theory that derives the two-part structure.
- Its findings are reported at the scale of two-hidden-layer and one-hidden-layer fully connected networks; later papers test whether they survive at the scale of modern architectures ([[papyan2018full]] does, with a change in what the outliers are attributed to).
- The paper does not count the outliers against the number of classes and does not decompose the Hessian; [[sagun2017empirical]] does both.
- The identifier resolves to the arXiv preprint, whose comment says it is an ICLR submission of 2016 updated to match another version. The first version was titled "Singularity of the Hessian in Deep Learning"; the version read here carries the later title.