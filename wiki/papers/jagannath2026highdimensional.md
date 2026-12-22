---
type: paper
title: "High-dimensional limit theorems for adaptive variants of SGD I: Ballistic limits"
authors: [Aukosh Jagannath, Varnan Sarangian]
year: 2026
venue: arXiv preprint
arxiv: "2611.19059"
summary: Proves closed high-dimensional equations for online SGD with momentum, Adam and Muon, and compares the four optimizers on matrix and tensor PCA and on Gaussian mixtures.
review: draft
---

## What it shows

- Writes online SGD, SGD with momentum, Adam, Muon with an exact polar factor, Muon with a fixed number of Newton-Schulz steps and combinations by layer as one recursion: an exponential moving average of features of the gradient, and a step along a function of that average (Section 2).
- Proves that summary statistics of such an algorithm converge to the solution of an ordinary differential equation, under conditions that extend those of [[benarous2022highdimensional]] (Theorem 2.6). The moving average is much faster than the statistics, so only its stationary law enters the limit.
- Shows for two-layer networks and generalized linear models on Gaussian mixtures that SGD, Adam and Muon close on the same statistics, the inner products of students, teachers and class means together with the last-layer weights. Only the right-hand side of the equation changes (Propositions 9.2 and 9.3).
- Derives the equations of matrix and tensor PCA for momentum and Adam, next to the known ones for SGD. For matrices the long-time alignment with the signal is a formula in the step size and the signal-to-noise ratio (Propositions 3.1 and 8.4, Table 1).
- Finds two regimes on matrix PCA. In one, SGD is ahead at the start and Adam is ahead after a finite time. In the other, at a larger step size, SGD and momentum lose the signal and Adam keeps it (Proposition 3.1).
- Relates the direction of change of the limiting risk to an effective sharpness: the risk falls when this quantity is below two over the step-size constant and rises when it is above (Section 3.2, Propositions 3.2 and 3.3).

## Limits

- The limit is for a fixed time horizon, which means a number of steps of order one over the step size. The long-time alignments are fixed points of the limiting equation, reached after the dimension has gone to infinity.
- Fresh data at every step. The parameters of the network number a fixed multiple of the input dimension, so the width stays fixed.
- The constant inside Adam's square root stays positive as the dimension grows. It is sent to zero only afterwards, in the formulas for PCA. The version of Adam has no bias correction.
- The results on network models ask for a loss with three continuous derivatives of polynomial growth, which leaves out ReLU. For Adam the initial weights, the teachers and the class means must be spread over the coordinates, with no entry larger than the inverse square root of the dimension times a small power of it (Section 9).
- The paper treats the ballistic phase only. Fluctuations around fixed points, which decide what happens from a random start, are left to a second part.
- The captions of Figures 1 and 4 give the limit of the effective sharpness as `c_δ/2`, while Proposition 3.3 and the text give `2/c_δ`.
