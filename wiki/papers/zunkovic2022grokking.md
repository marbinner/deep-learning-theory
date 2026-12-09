---
type: paper
title: "Grokking phase transitions in learning local rules with gradient descent"
authors: [Bojan Žunkovič, Enej Ilievski]
year: 2022
venue: arXiv preprint
arxiv: "2210.15435"
summary: Shows that grokking is a phase transition in two solvable perceptron models of linearly separable data, computes its critical exponent, grokking probability and grokking-time distribution, and connects it to the locality of the rule.
review: draft
---

## What it shows

- Defines the grokking probability as the probability that a training set drawn from a linearly separable distribution can be trained to zero test error, and the grokking time as the time between zero training error and zero test error, for a perceptron trained by gradient flow with $\ell_1$ and $\ell_2$ penalties (Sections 3.1 and 3.2).
- Reports [[Grokking in a solvable perceptron model is a phase transition]]: for one-dimensional exponential data the test error falls to zero with critical exponent $1$, for data in $D$ dimensions uniform on shifted balls the critical exponent is $(D+1)/2$ for isotropic densities that do not vanish at the boundary, and the paper computes the grokking probability and the grokking-time distribution for both (Sections 3.1 and 3.2).

> [!notation]
> - $D$ — the dimension of the input, as in the result note above.

- Reports that the $\ell_1$ penalty gives a larger grokking probability and a shorter grokking time than the $\ell_2$ penalty at equal strength, and that for an infinitesimal class gap only the $\ell_1$ penalty keeps the grokking probability finite (Sections 3.1.2 and 3.2.2).
- Builds a tensor-network map between a local-rule teacher and a perceptron student, and reports that learning a one-local rule of cellular-automaton type shows a first-order transition with a jump of $1/4$ in the test error for exact attention tensors and a second-order transition with critical exponent below one for sampled ones, and that the average effective dimension of the features drops sharply at the transition (Sections 4.2.3 and 4.3).
- Reports that grokking and structure formation are related on the ensemble level but not run by run: simple feature-space structures can appear with high test error, and zero test error can occur without apparent structure (Sections 4.3.2 and 5).

## Limits

The solvable models are perceptrons on synthetic data with fixed regularisation strengths; the tensor-network student is a shallow attention model on one- and two-local rules, and the paper states that extending the theory to deep neural networks is difficult within its framework. The critical exponent of the full tensor-network model depends on the regularisation, unlike the linear case.
