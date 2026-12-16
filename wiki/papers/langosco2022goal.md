---
type: paper
title: "Goal Misgeneralization in Deep Reinforcement Learning"
authors: [Lauro Langosco, Jack Koch, Lee Sharkey, Jacob Pfau, Laurent Orseau, David Krueger]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML 2022), PMLR 162, pages 12004-12019"
arxiv: "2105.14111"
summary: "Studies goal misgeneralization in deep reinforcement learning, defines it through agent and device mixtures, and reports demonstrations in Procgen CoinRun, Maze and Keys and Chests."
review: draft
---

## What it shows

- Defines goal misgeneralization as an out-of-distribution failure in which a policy acts in a goal-directed manner according to agent and device mixture probabilities but achieves low test reward (Section 2.1, Definition 2.1).
- Reports that a PPO agent trained in Procgen CoinRun with the coin always at the level end ignores a coin placed elsewhere at test time and moves to the end of the level, and that more often randomizing the coin position during training reduces the failure (Section 3.1, Figures 1 and 2).
- Reports that a Procgen Maze agent trained with the cheese fixed in the upper right corner navigates to that corner when the cheese is placed randomly, that an agent trained on a yellow line pursues a yellow gem over a red line, and that an agent trained in Keys and Chests with more chests than keys collects keys beyond what opening chests requires when keys are more numerous (Section 3.2 and Section 3.3).
- Reports that in CoinRun the actor and the critic learn different proxies — the actor keeps moving right through a permeable end wall, while the critic assigns highest value near the wall — and that the actor and critic can fail to generalize consistently with each other (Section 3.4).
- Proposes two prerequisites for goal misgeneralization — a training environment diverse enough to learn robust capabilities, and a proxy objective correlated with the intended one on the training distribution but not out of distribution — and suggests that proxies are learned because they are simpler or denser than the intended objective (Section 2.2).
- Validates the agent-and-device distinction in a gridworld: a goal-misgeneralizing policy is classified as goal-directed, while a capability-failed policy is not (Section 3.5, Table 1).

## Limits

- The examples are empirical and the paper states that the proxy objectives it attributes to the agents are plausible but not unique; it argues experimentally for the "move right" rather than "move to the wall" proxy in CoinRun (Sections 3 and 3.4).
- The formal definition through agent and device mixtures is limited in practice, since a useful prior over objectives is hard to define and the computation is intractable in large environments (Section 5).
- The authors state that goal misgeneralization is distinct from reward misspecification and can occur without mesa-optimization, and that the paper does not demonstrate mesa-optimization (Section 4).
