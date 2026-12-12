---
type: paper
title: "Exploration by Random Network Distillation"
authors: ["Yuri Burda", "Harrison Edwards", "Amos Storkey", "Oleg Klimov"]
year: 2019
venue: "International Conference on Learning Representations 2019"
arxiv: "1810.12894"
summary: "Introduces random network distillation, an exploration bonus that is the error of a predictor network in matching a fixed randomly initialized target network, and reports state of the art on several hard exploration Atari games."
review: draft
---

## What it shows

- An exploration bonus for reinforcement learning: a fixed, randomly initialized target network maps an observation to an embedding, a predictor network is trained by gradient descent to reproduce it, and the squared prediction error on an observation is added to the environment's reward (Section 2.2).
- The prediction problem is chosen to be deterministic, and the target network can be chosen deterministic and inside the model class of the predictor, which obviates the stochasticity and model-misspecification sources of prediction error; the stochasticity of a forward-dynamics target is what produces the noisy-TV problem (Section 2.2.1).
- A way to combine the intrinsic and extrinsic reward streams: the return is linear in the rewards, so two value heads are fitted on the two returns and added, which also lets the two streams use different discount factors (Section 2.3).
- Normalization of the intrinsic reward by a running estimate of the standard deviation of the intrinsic returns, and of the observations by their running mean and standard deviation, clipped to $[-5,5]$ (Section 2.4).
- On Montezuma's Revenge, an agent that maximizes only the RND bonus finds more than half of the rooms, and the agent that combines the bonus with [[Proximal policy optimization]] (PPO) finds 22 of the 24 rooms of the first level and occasionally passes it; the paper also reports state of the art performance on Gravitar and Venture (Abstract, Sections 1, 3.1 and 3.6).

## Limits

- The paper reports that the bonus handles local exploration, the consequences of short-term decisions, while global exploration that needs coordinated decisions over long horizons is beyond the method (Section 5).
- The reinforcement-learning experiments are on six hard exploration Atari games with a CNN or an RNN policy and PPO; the paper does not evaluate other environments or other policy optimization algorithms (Sections 3.6 and A.5).
- The two-value-head combination is necessary for reward streams with different characteristics, but the paper reports that two heads gave no benefit over one when both streams were episodic (Section 3.2).
