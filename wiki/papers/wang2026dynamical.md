---
type: paper
title: "Dynamical coarse-graining of neural-network training"
authors: [Lin-Juan Wang, Da Li, Huiling Duan, Jianxiang Wang]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.36180"
summary: "Asks when a few functions of the weights follow an equation of their own during training, and derives one for ReLU units that keep their activation patterns, with five moments for each pattern."
review: draft
---

## What it shows

- **When a state closes.** For a family of losses whose gradients point in all directions, the outputs on the training inputs have an equation of their own exactly if the tangent kernel is a function of these outputs (Theorem 1). For one loss this is enough but not necessary. A list of functions of the weights closes exactly if its velocity is constant wherever the list is constant (Theorem 2).
- **A bound by the rank.** If an observation is a smooth function of a state, the state has at least as many coordinates as the derivative of the observation has rank (Theorem 3b).
- **ReLU units with fixed patterns.** In a two-layer ReLU network with one input, a bias and a trained output layer, the units that are active on the same training examples form a pattern. As long as no unit changes its pattern, five averages over each pattern follow a closed equation: those of $aw$, $ab$, $a^2+w^2$, $a^2+b^2$ and $wb$ (Eqs. 5 to 10). In an experiment with 240 units and three patterns, 15 moments reproduce the training of 720 weights up to numerical accuracy.
- **The whole function needs more.** For $m$ units with different kinks a smooth state that determines the function on the whole line has at least $2m$ coordinates (text after Theorem 3).

> [!notation]
> - $a$ — the output weight of a unit. $w$ and $b$ are its input weight and its bias.

## Limits

The closure ends when a unit passes through zero on a training example. The lower bound is about the function on all inputs, not about the outputs on the training set or the loss. For smooth activations such as GELU the paper does not claim a closure with five moments. The first two theorems are general criteria and name no small state.
