---
type: hub
summary: "Algorithms of deep reinforcement learning, from value-based methods to the policy optimization used to train language models, and the environments they are measured in."
symbol: '\nabla \log \pi_\theta(a \mid s)'
---

Each entry below is a catalogue entry: one algorithm or environment, with the properties that define it, the paper that introduced it, and the statements of the wiki about it. The [[catalogue]] shows each family as a table.

## Value-based methods

- [[Q-learning]] (rl-algorithm) — learns the optimal action values by bootstrapped updates.
- [[Deep Q-network]] (rl-algorithm) — Q-learning with a convolutional network, experience replay and a target network.
- [[Double DQN]] (rl-algorithm) — decouples the choice of action from its evaluation in the target.
- [[Dueling network]] (rl-algorithm) — separate streams for the state value and the advantages.
- [[Prioritized experience replay]] (rl-algorithm) — replays transitions in proportion to their temporal-difference error.
- [[Rainbow]] (rl-algorithm) — the combination of six extensions of DQN.
- [[Distributional reinforcement learning]] (rl-algorithm) — learns the distribution of returns, not only its mean.

## Policy gradient and actor-critic methods

- [[REINFORCE]] (rl-algorithm) — the likelihood-ratio policy gradient with Monte Carlo returns.
- [[Advantage actor-critic]] (rl-algorithm) — a policy gradient with a learned value baseline, synchronous or asynchronous (A2C, A3C).
- [[Trust region policy optimization]] (rl-algorithm) — policy updates within a bound on the KL divergence.
- [[Proximal policy optimization]] (rl-algorithm) — a clipped surrogate objective that keeps updates close to the old policy.
- [[Generalized advantage estimation]] (rl-algorithm) — an exponentially weighted estimate of the advantage.
- [[Deep deterministic policy gradient]] (rl-algorithm) — an actor-critic method for continuous actions with a deterministic policy.
- [[Twin delayed DDPG]] (rl-algorithm) — DDPG with two critics, delayed updates and target smoothing.
- [[Soft actor-critic]] (rl-algorithm) — an off-policy actor-critic method that maximizes reward plus entropy.
- [[IMPALA]] (rl-algorithm) — distributed actor-learner training with V-trace off-policy correction.

## Model-based and search

- [[AlphaZero]] (rl-algorithm) — self-play with Monte Carlo tree search guided by a policy and value network.
- [[MuZero]] (rl-algorithm) — tree search with a learned model of the dynamics, reward and value.
- [[Dreamer]] (rl-algorithm) — learning behaviour in the imagination of a learned world model.
- [[Decision Transformer]] (rl-algorithm) — reinforcement learning as sequence modelling conditioned on the return.
- [[Conservative Q-learning]] (rl-algorithm) — offline reinforcement learning with a penalty on the values of unseen actions.

## Reinforcement learning for language models

- [[Reinforcement learning from human feedback]] (rl-algorithm) — a reward model fit to human preferences, then the policy optimized against it.
- [[Direct preference optimization]] (rl-algorithm) — fits the policy to preferences directly, with no reward model and no sampling.
- [[Identity preference optimization]] (rl-algorithm) — a preference objective that does not assume the Bradley-Terry model.
- [[Kahneman-Tversky optimization]] (rl-algorithm) — learns from unpaired desirable and undesirable outputs.
- [[SimPO]] (rl-algorithm) — a reference-free preference objective with a length-normalized reward.
- [[Group relative policy optimization]] (rl-algorithm) — a policy gradient whose baseline is the mean reward of a group of samples, without a critic.
- [[REINFORCE leave-one-out]] (rl-algorithm) — a policy gradient whose baseline is the mean reward of the other samples.
- [[DAPO]] (rl-algorithm) — decoupled clipping and dynamic sampling for policy optimization at scale.
- [[Group sequence policy optimization]] (rl-algorithm) — group relative optimization with ratios over whole sequences.
- [[Reinforcement learning with verifiable rewards]] (rl-algorithm) — reinforcement learning against a reward that a program computes, such as a checked answer.
- [[Expert iteration]] (rl-algorithm) — alternates sampling, keeping the successful samples and fine-tuning on them.

## Environments

- [[Arcade Learning Environment]] (environment) — Atari 2600 games as a benchmark of reinforcement learning from pixels.
- [[MuJoCo locomotion tasks]] (environment) — simulated robots with continuous control.
- [[DeepMind Control Suite]] (environment) — continuous control tasks on MuJoCo with a standard reward.
- [[Procgen Benchmark]] (environment) — procedurally generated games that measure generalization.
- [[Go]] (environment) — the board game as an environment of self-play.
- [[StarCraft II Learning Environment]] (environment) — the real-time strategy game as an environment.
- [[NetHack Learning Environment]] (environment) — the procedurally generated dungeon game as an environment.
- [[Classic control tasks]] (environment) — cart-pole, mountain car, acrobot and pendulum.
