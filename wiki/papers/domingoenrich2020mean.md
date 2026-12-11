---
type: paper
title: "A mean-field analysis of two-player zero-sum games"
authors: [Carles Domingo-Enrich, Samy Jelassi, Arthur Mensch, Grant M. Rotskoff, Joan Bruna]
year: 2020
venue: "NeurIPS 2020"
arxiv: "2002.06277"
summary: Studies gradient descent-ascent on two-player zero-sum games through the distributions of the players' particles, with guarantees for the entropy-regularized and Wasserstein-Fisher-Rao flows measured by the Nikaido-Isoda error.
review: draft
---

## What it shows

- Pure Nash equilibria of continuous games may not exist, while mixed equilibria, global saddle points of the expected loss over distributions of strategies, are guaranteed under compactness and continuity (Glicksberg's theorem, cited by the source).
- Gradient descent-ascent on the particles' positions may fail in simple nonconvex-nonconcave games: in the paper's example of Subsec. G.2, on a polynomial on the line outside its compact framework, the particle distributions collapse to a stationary point that is not a mixed Nash equilibrium.
- If the entropy-regularized interacting Wasserstein gradient flow converges in time, its limit is the fixed point of the coupled Gibbs equations, and with a low enough temperature it is an epsilon-Nash equilibrium of the game (Theorem 1); the temperature trades accuracy of the equilibrium against speed of convergence, and no convergence-in-time guarantee is given.
- The time-averaged measures of the Wasserstein-Fisher-Rao flow reach a Nikaido-Isoda error at most epsilon at a time that is the inverse square root of the product of the position and weight step sizes, when the position-to-weight step-size ratio is small enough (Theorem 2); the guarantee is on an average at a finite horizon, not on the measures themselves.
- The empirical measures of the particle systems converge to the mean-field dynamics as the number of particles grows (Theorem 3).
- On polynomial games over spheres and on mixture-of-generators GAN training, the lifted dynamics outperform mirror descent in high dimensions (Section 5, experiments).

## Limits

The guarantees are qualitative, without rates (the paper says so in its conclusions); Theorem 1 characterizes stationary points but does not prove convergence in time; Theorem 2 involves time-averaging and a finite horizon; the paper's discussion notes that Theorem 2 needs gamma/alpha small, so mirror descent is the main driver of the dynamics, while experiments prefer larger ratios.
