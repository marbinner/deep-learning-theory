---
type: paper
title: "Deep Reinforcement Learning from Human Preferences"
authors: ["Paul Christiano", "Jan Leike", "Tom B. Brown", "Miljan Martic", "Shane Legg", "Dario Amodei"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.03741"
summary: "Learns a reward model from human comparisons between pairs of trajectory segments and trains a policy by reinforcement learning against the reward it predicts, without access to the environment's reward function."
review: draft
---

## What it shows

- Introduces a method that learns a reward function from human preferences between short trajectory segments and simultaneously trains a policy to maximize the predicted reward, with the reward model fitted by supervised learning to the comparisons collected so far (Section 2.2).
- Models the human's preference between two segments by the Bradley–Terry model, with the probability of a preference exponential in the sum of the predicted rewards over the segment, and fits the reward model by cross-entropy to the comparisons (Section 2.2.3, Equation (1)).
- On eight simulated robotics tasks in MuJoCo and seven Atari games, with feedback on less than 1% of the agent's interactions, the method nearly matches reinforcement learning from the true reward on the robotics tasks with 700 human comparisons, and learns substantially on most Atari games with 5,500 comparisons, matching or exceeding the true reward on some (Abstract, Sections 3.1.1 and 3.1.2).
- Learns novel behaviours from about an hour of human feedback: a Hopper backflip, a one-legged Half-Cheetah run and driving alongside traffic in Enduro (Section 3.2).
- Ablations show that comparisons beat absolute scores on the continuous-control tasks, that online queries beat queries collected only at the start, and that segments beat single frames (Section 3.3).

## Limits

The paper reports no theoretical guarantee and no bound on the number of comparisons needed; every result is an experiment on the two domains. When feedback is collected only at the start of training, maximizing the partial reward that the predictor captures can lead to behaviour that is undesirable as measured by the true reward, which the paper shows on Pong (Section 3.3). Real human feedback was similar to or slightly worse than synthetic feedback from an oracle on most Atari games, and on Qbert the method failed to beat the first level with real feedback; the paper attributes the gap to human error in labeling, inconsistency between contractors and an uneven rate of labeling (Section 3.1.2). The feedback came from non-expert contractors and from the authors.
