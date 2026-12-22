---
type: paper
title: "Escaping mediocrity: how two-layer networks learn hard generalized linear models with SGD"
authors: [Luca Arnaboldi, Florent Krzakala, Bruno Loureiro, Ludovic Stephan]
year: 2023
venue: arXiv preprint
arxiv: "2305.18502"
summary: "Computes how long one-pass SGD needs to find the direction of a quadratic target with two-layer networks of any width, from the deterministic equations started with the small overlap of random weights."
review: draft
---

## What it shows

- Studies one-pass SGD on phase retrieval, a target that is the square of one projection of a Gaussian input plus noise, with a two-layer network with quadratic activation. The weight vectors are kept on a sphere (Section 2, Eq. (14)).
- For one neuron the overlap with the target follows an ordinary differential equation (Eq. (19)). A learning rate above a bound does not learn, and a finite learning rate leaves an excess risk (Eq. (20)).
- Linearizes this equation at small overlap and gives two formulas for the time of escape, of the order $\log d$. They average over the random start before or after solving for the time (Eqs. (22) and (23)). There is a learning rate that minimizes the number of samples.
- A larger width improves the number of samples by a constant factor only (Section 4).
- Compares with a stochastic differential equation that has the noise of the steps (Eqs. (25) to (27), Appendix D). The authors find that the noise changes the time of escape little, and conclude that it "does not play a crucial role in escaping mediocrity for this problem" (Section 5).

## Limits

- The formulas come from the equation in the limit of high dimension, started with an overlap of order $d^{-1/2}$. The paper does not prove that this is allowed for the $\log d$ times in question, and compares with simulations.
- The formulas are for the average time of escape. The law of the time over runs is not derived.
- The target and the activation are quadratic. The authors expect the conclusions to hold, up to constants, for other activations with information exponent two (Section 1).
