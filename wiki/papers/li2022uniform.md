---
type: paper
title: "On uniform-in-time diffusion approximation for stochastic gradient descent"
authors: [Lei Li, Yuliang Wang]
year: 2023
venue: "Methods and Applications of Analysis 30(3), 95-112 (2023)"
arxiv: "2207.04922"
summary: Proves a uniform-in-time second-order weak diffusion approximation for constant-step-size SGD when the expected loss is strongly convex, and bounds how long it holds for a general nonconvex loss.
review: draft
---

## What it shows

- Under strong convexity of the expected loss and smooth confining random losses, a modified stochastic differential equation with diffusion coefficient equal to the gradient noise covariance inside a ball approximates the iterates of constant-step-size SGD with weak second-order error uniformly in time, for initial distributions supported in that ball (Theorem 1, Section 3).
- For a general nonconvex loss, the same second-order approximation holds only up to a time of order $\log(1/\eta)$ in the learning rate (Section 4.2, Proposition 2).
- The paper notes that the large deviation analysis near local minimizers took a uniform-in-time approximation for granted, and that near a saddle the diffusion approximation is valid only up to the logarithmic time scale at which the saddle is predicted to be escaped (Section 4.1 and Section 4.2).

## Limits

- The uniform-in-time theorem requires the expected loss to be strongly convex on the whole space; the paper states that convexity is only needed on the compact set the iterates visit, and leaves the general nonconvex case as future work (Remark 3 and Section 4.3).
- The nonconvex bound of Proposition 2 is a positive-time validity window, not an approximation valid for all time; the paper says it is not realistic to use it to justify the predicted saddle escape time (Section 4.2).
- The diffusion coefficient of the approximating SDE is modified outside a ball so that it has compact support; the paper says its order-$\sqrt{\eta}$ size is what makes the nonconvex extension difficult (Section 4.3).
