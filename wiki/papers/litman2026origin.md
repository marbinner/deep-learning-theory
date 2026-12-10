---
type: paper
title: "The Origin of Edge of Stability"
authors: [Elon Litman]
year: 2026
venue: "arXiv preprint"
arxiv: "2604.20446"
doi: 10.48550/arXiv.2604.20446
summary: Derives the edge of stability from a functional on consecutive gradient descent iterates, showing that the curvature is forced toward two over the step size and that oscillations at the threshold cancel rather than drift.
review: draft
---

## What it shows

- A functional on consecutive iterates, the *edge coupling*, has criticality conditions that reproduce the gradient descent update; differencing the condition gives a step recurrence whose stability boundary is $2/\eta$.
- The one-step loss change is a product of the squared step norm and the deviation of the effective curvature from $2/\eta$. Summing it over a trajectory telescopes the loss change, so the maximum curvature is bounded below by a value that approaches $2/\eta$ as the accumulated squared step norms grow, and the weighted average effective curvature converges to $2/\eta$ if the loss is additionally bounded above along the trajectory.
- The mean value theorem localizes the two step-averaged Hessians to the true Hessian at interior points of each step segment, so the forcing is a statement about the Hessian eigenvalue and not only about an average.
- Above the threshold the step norm grows geometrically, while inside the oscillatory stability window a recurrence with multipliers in $[-1,0]$ has no secular drift. The paper gives these as the two stability mechanisms that keep the trajectory near the edge.
- Setting both gradients of the edge coupling to zero classifies fixed points and period-two orbits, and for two-layer linear networks the period-doubling branch appears continuously on the large-step-size side of the threshold.

## Limits

- The forcing theorems require a twice continuously differentiable loss bounded below, and the bifurcation analysis requires four derivatives; the paper says this excludes ReLU activations unless they are smoothed.
- The forcing theorems say that curvature visits $2/\eta$; the paper says they do not predict how long the trajectory spends there or how the loss decreases during the edge-of-stability phase.
- The paper analyzes full-batch gradient descent. It extends the forcing to mini-batch stochastic gradient descent in an appendix, but the main statements are for the deterministic iteration.
