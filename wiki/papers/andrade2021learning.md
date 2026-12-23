---
type: paper
title: "Learning in Matrix Games can be Arbitrarily Complex"
authors: [Gabriel P. Andrade, Rafael Frongillo, Georgios Piliouras]
year: 2021
venue: "Proceedings of Thirty Fourth Conference on Learning Theory (COLT 2021), PMLR 134, 159–185"
arxiv: "2103.03405"
summary: "Proves that a standard learning rule for games, the replicator dynamics, approximates any smooth differential equation for a given time if the payoff matrix is chosen for it, and builds a game that shows the Lorenz attractor."
review: draft
---

## What it shows

The replicator dynamics is the continuous form of the multiplicative weights update. For one payoff matrix $A$ and one mixed strategy $u$ it is $\dot u_i=u_i\bigl((Au)_i-u\cdot Au\bigr)$ (equation (3) of the paper, which writes $x$ for $u$).

- **Any flow (Theorem 1).** Take a flow of a system of differential equations with a continuously differentiable right side on a simplex. For any accuracy and any finite time there are a number of actions and a payoff matrix for which the replicator dynamics follows this flow up to the accuracy during this time, after a smooth change of variables on a subset of its strategies.
- **How it is built (Theorems 2 and 3).** The right side is approximated by polynomials. This gives a generalized Lotka–Volterra system. It is put into an ordinary Lotka–Volterra system with more variables by a known trick, and this is the replicator dynamics up to a change of variables. The last two steps are exact.
- **Example.** The Lorenz system has a form for which no approximation is needed. The paper gives a matrix game whose learning dynamics moves on the Lorenz attractor. The regret still tends to zero.

## Limits

- The learning rule moves the strategies of players. It is not the gradient flow of one training loss, so its solutions may come back to earlier points.
- The number of actions depends on the flow and on the accuracy. The paper gives no bound for it in Theorem 1.
- What is said here was read in version 1 on arXiv: Sections 2 to 5. The full proofs in the appendix were not checked.

> [!notation]
> - $A$ — the payoff matrix.
> - $u$ — the mixed strategy, a probability vector.
