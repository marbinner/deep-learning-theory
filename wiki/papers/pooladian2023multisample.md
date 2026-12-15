---
type: paper
title: "Multisample Flow Matching: Straightening Flows with Minibatch Couplings"
authors: [Aram-Alexandre Pooladian, Heli Ben-Hamu, Carles Domingo-Enrich, Brandon Amos, Yaron Lipman, Ricky T. Q. Chen]
year: 2023
venue: "International Conference on Machine Learning (ICML), 2023"
arxiv: "2304.14772"
summary: "Trains a flow matching model on a minibatch coupling of the sources and the targets instead of independent pairs; with batch optimal transport the variance, the straightness and the excess cost vanish as the batch grows."
review: draft
---

## What it shows

- Any joint distribution of the source and the target with the right marginals may replace the independent one in the conditional flow matching objective, and the optimal vector field of the objective still maps between the two marginals (Lemma 3.1); the choice of the coupling is therefore free, and what it decides is the variance of the regression target and the shape of the paths.
- The quantity the source bounds — the mean squared difference between the endpoint direction and the marginal field, averaged over points and times, which the source says is not the gradient variance but a good proxy for it — is at most the squared norm of the derivative of the model in its parameters times the value of the joint objective (Lemma 3.2, Equation 17), so a low optimal value of the joint objective is a desirable property of a coupling. With independent pairs the value generally cannot reach zero, because infinitely many pairs have a conditional path through any given point.
- The straightness of the flow, the mean squared difference between its velocity and the straight line from its start to its end, is non-negative and zero exactly when the paths are straight (Equations 18 and 19); with independent pairs it is far from zero.
- With batch optimal transport, that is, the exact optimal transport plan within each minibatch, the value of the joint objective at the optimum, the straightness and the excess transport cost all converge to zero as the batch size grows (Theorem 4.2, proved as Theorems D.2 and D.4 under bounded supports, continuity of the optimal transport map and weak convergence of the empirical plan).
- On downsampled images the batch couplings give more consistent samples at a small number of function evaluations than the baselines, and the final values of the joint objective at convergence — upper bounds on the variance of the marginal vector field — fall from 10.72 for CondOT, the coupling that conditions on the two endpoints independently, to 0.24 for BatchOT (Figure 2, Section 4).

## Limits

- The convergence of Theorem 4.2 is in the batch size at a fixed pair of distributions, not in the number of samples: it says that the batch plan approaches the plan of the population, and says nothing about the error of a network fitted to the objective from a finite dataset.
- The source says two of its three assumptions for Theorem 4.2 are not directly verifiable: the continuity of the optimal transport map, for which it gives the sufficient condition (A2') of a common compact convex support with Hölder densities bounded below, and the weak convergence of the empirical plan, the last of which the paper proves only for the batch optimal transport coupling itself (Proposition D.1).
- The comparison of couplings is measured by the straightness of the exact flow and by sample quality at a few function evaluations, not by any bound on the estimation error of the trained velocity field.