---
type: paper
title: "Approximation Theory for Neural Networks: Old and New"
authors: ["Soumendu Sundar Mukherjee", "Himasish Talukdar"]
year: 2026
arxiv: "2605.21451"
doi: "10.1016/bs.host.2026.06.003"
venue: "Handbook of Statistics, Volume 55: Neural Networks, 199-223"
summary: "A survey of universal approximation theorems for feedforward networks, with a proof of the classical sigmoidal theorem and a review of the non-polynomial characterization, Barron's rate and depth-width results."
review: draft
---

## What it shows

- **The basic density results.** Theorem 2.1 approximates a Lipschitz function on an interval by a one-layer Heaviside network with width proportional to the Lipschitz constant over the accuracy, and Theorem 2.2 approximates a continuous function $f:\mathbb{R}^{d}\to\mathbb{R}$ in $L^1$ over the unit cube by a two-layer ReLU network. Theorem 2.1 is proved in the survey; the proof of Theorem 2.2 is referred to the lecture notes of Telgarsky (2021).
- **Cybenko's theorem.** Definition 2.1 fixes what a sigmoidal activation is, and Theorem 2.3 states and proves that a one-layer network with a continuous sigmoidal activation is uniformly dense in the continuous functions on the unit cube. The proof is the Hahn–Banach and Riesz argument of [[cybenko1989]].
- **The non-polynomial characterization.** Theorem 2.5 states the result of [[leshno1993]]: for a continuous activation, the one-layer networks are dense in the continuous functions on the unit cube if and only if the activation is not a polynomial. The survey refers to Pinkus's survey for the proof, and notes that Pinkus attributes the result to Schwartz (1944).
- **Barron's rate.** Definition 2.2 defines the Barron norm, and Theorem 2.6 states the bound of [[barron1993universal]]: a target with finite Barron norm is approximated in squared $L^2$ over a ball to an error that is at most a constant over the number of neurons, with the constant four times the squared radius of the ball times the squared Barron norm.
- **Depth and width.** Sections 2.4 and 3 review separation results, minimum-width results, quantitative depth-width bounds and Kolmogorov–Arnold networks. Theorems 2.8 and 3.2 are stated without proof, as results of Li et al. (2023) and Liu et al. (2025).

## Limits

- The survey is selective and reports the results of others; Theorem 2.2 is stated with a reference to the lecture notes of Telgarsky (2021) rather than proved, and Theorems 2.5 and 2.6 are stated but not proved, with the proof of Theorem 2.5 deferred to the survey of Pinkus (1999).
- It is a survey of approximation theory, not of optimization or statistical generalization: the theorems it states choose the weights, and none of them says that training finds them.
