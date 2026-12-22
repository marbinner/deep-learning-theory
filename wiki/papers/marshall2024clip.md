---
type: paper
title: "To Clip or not to Clip: the Dynamics of SGD with Gradient Clipping in High-Dimensions"
authors: [Noah Marshall, Ke Liang Xiao, Atish Agarwala, Elliot Paquette]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.11733"
summary: "Derives and proves equations for the risk of one-pass SGD with clipped gradients on least squares in high dimension, and uses them to say when clipping helps."
review: draft
---

## What it shows

- One-pass SGD on least squares with gradients that are clipped to a maximal norm.
- Theorem 7: the risk along SGD stays close to the risk along a diffusion, with an error of the order $\log(d)\,d^{-1/2}$ times an exponential of the number of steps over the dimension.
- Two numbers describe the clipping: by how much it shortens the average gradient, and by how much it reduces the variance.

## Limits

- Assumption 5 asks that these two numbers are Lipschitz functions of the risk in a stated sense. For Gaussian inputs this holds. In general it is an assumption on how the weights enter.
- The model is linear.
