---
type: paper
title: "FeUdal Networks for Hierarchical Reinforcement Learning"
authors: ["Alexander Sasha Vezhnevets", "Simon Osindero", "Tom Schaul", "Nicolas Heess", "Max Jaderberg", "David Silver", "Koray Kavukcuoglu"]
year: 2017
venue: "International Conference on Machine Learning 2017 (PMLR 70)"
arxiv: "1703.01161"
summary: "FeUdal Networks: a Manager sets directional goals in a learned latent space at a lower temporal resolution; a Worker is intrinsically rewarded for following them, improving long-term credit assignment on Atari and memory tasks."
review: draft
---

## What it shows

- FeUdal Networks (FuN): a two-level architecture in which a Manager and a Worker share a perceptual module that computes a latent representation of the observation; the Manager sets a normalized goal vector at a lower temporal resolution, and the Worker produces primitive actions conditioned on its own recurrent state and on the projection of recent goals (Section 3, Eq. (1)-(6)).
- The Manager is trained by an approximate transition policy gradient that updates its goal toward the direction in latent space the Worker actually moved over a horizon $c$, weighted by the Manager's advantage; the Worker is trained by an intrinsic reward proportional to the cosine similarity between the latent displacement and the goals it was given, added to the environment reward with weight $\alpha$ (Section 3.2, Eq. (7)-(8)).

> [!notation]
> - $c$ — the Manager's prediction horizon: the number of environment steps over which the Manager's goal is defined and the Worker's intrinsic reward is averaged; in the experiments of Section 5 the paper sets the dilation radius $r=10$ and uses it also as the horizon $c$.
> - $r$ — the dilation radius of the Manager's dilated LSTM: the number of groups of sub-states of which its recurrent state is composed, set to 10 in the experiments.
> - $\alpha$ — the weight of the Worker's intrinsic reward against the environment reward in the Worker's objective, sampled from the uniform distribution on $[0,1]$ per run in the experiments.
- The goals are directions in latent state space rather than absolute locations, which the paper argues allows structural generalization: the same directional sub-goal invokes a sub-policy valid in a large part of the latent space; the ablations report that directional goals and the transition policy gradient are both important, and that the "non-Feudal" variant with gradients flowing end-to-end performs significantly worse (Sections 3.2 and 5.4).
- The Manager's recurrent network is a dilated LSTM, which the paper reports lets the Manager operate at a low temporal resolution while still processing every input; the ablation with a vanilla LSTM in the Manager "fails catastrophically" (Section 4.1 and 5.4).
- Experiments: on Montezuma's Revenge FuN solves the first room in fewer than 200 epochs and reaches scores up to 2600, while the LSTM baseline takes over 300 epochs to reach score 400 and stagnates there until about 900 epochs (Section 5.1); on the DeepMind Lab water maze, T-maze and non-match memory tasks FuN learns faster than the LSTM baseline and reaches a higher final reward (Section 5.3); a transferred FuN agent whose parameters were extracted from an agent trained with action repeat 4 outperforms every method when the same agent is trained without action repeat, with positive transfer on each environment tested (Section 5.5).

## Limits

The paper reports experiments only; the transition policy gradient is an approximation whose correctness the paper conditions on a von Mises-Fisher form of the transition model that is assumed rather than verified (Section 3.3). The comparison with Option-Critic on Asterix and Zaxxon reads scores off the original paper's plots rather than rerunning it (Section 5.2). The memory tasks of Section 5.3 include reward as part of the observation, and the visual memorization tasks are custom-built rather than standard benchmarks. The paper gives no statement about when the intrinsic reward guides exploration to a goal rather than away from one, and the weight $\alpha$ of the intrinsic reward is sampled per run rather than set by a rule.