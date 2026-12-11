---
type: paper
title: "Understanding plasticity in neural networks"
authors: ["Clare Lyle", "Zeyu Zheng", "Evgenii Nikishin", "Bernardo Avila Pires", "Razvan Pascanu", "Will Dabney"]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2303.01486"
summary: "Defines plasticity as the baseline loss minus the loss a network reaches on new targets, and shows empirically that no single network statistic explains its loss, which tracks the curvature of the loss landscape."
review: draft
---

## What it shows

- **A definition.** Plasticity is the ability of a network to update its predictions in response to a wide array of possible learning signals on the input distribution it was trained on, measured as the baseline loss minus the expectation, over a distribution of sampled losses, of the final loss reached after applying the optimizer to a sampled loss (Section 2.2, Eqs. (4) and (5)); the paper's measurements use a budget of two thousand steps (Section 3.1).
- **Two mechanisms in small problems.** After the labels of a memorized task are re-randomized, the default Adam optimizer diverges and saturates most rectified units (Section 4.1, Figure 1); and gradient descent moves the parameters to a sharper loss landscape with more gradient interference than a random walk of the same step size (Section 4.2, Figure 2).
- **No single statistic explains it.** 128 DQN agents on classification problems built from MNIST and CIFAR-10, each of weight norm, feature rank, dead units and weight rank correlates with plasticity loss positively in some problems and negatively in others, so none is a causal explanation (Section 5.2, Figure 3).
- **Interventions.** Layer normalization and a categorical output representation preserve plasticity best among those tried, and layer normalization improves double DQN on the [[Arcade Learning Environment]] (Sections 6.2 and 6.3).

## Limits

- The analysis is empirical: the paper offers the curvature of the loss landscape as a crucial factor determining a network's plasticity, particularly in value-based reinforcement learning algorithms, and says it is "difficult to characterize explicitly" (Section 1), not as a theorem.
- Most experiments are temporal-difference learning agents on small classification-like MDPs; the largest test is double DQN on the Arcade Learning Environment with three seeds per game (Section 6.3).
- The paper's own measurements of plasticity use a fixed probe distribution, a fixed optimizer and a budget of 2000 steps (Section 3.1); it says a different distribution over future targets might give different numbers.
