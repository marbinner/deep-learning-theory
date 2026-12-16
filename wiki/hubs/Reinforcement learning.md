---
type: hub
summary: "The theory of reinforcement learning with neural networks, the algorithms of deep reinforcement learning, from value-based methods to the policy optimization used to train language models, and the environments they are measured in."
symbol: '\nabla \log \pi_\theta(a \mid s)'
---

The first section lists the articles on the theory of reinforcement learning. Each entry of the sections after it is a catalogue entry: one algorithm or environment, with the properties that define it, the paper that introduced it, and the statements of the wiki about it. The [[catalogue]] shows each family as a table.

## Theory

- [[Markov decision processes]] (foundation) — states, actions, rewards and the Bellman equations: the setting of reinforcement learning.
- [[Multi-armed bandits]] (foundation) — the simplest problem of exploring against exploiting, with its regret bounds.
- [[Convergence of policy gradient methods]] — when gradient ascent on the expected return reaches an optimal policy although the return is not concave in the parameters of the policy.
- [[Temporal-difference learning with function approximation]] — when bootstrapped value estimates converge, and the combination of function approximation, bootstrapping and off-policy data under which they diverge.
- [[Sample complexity of reinforcement learning]] — how many interactions a near-optimal policy needs, in tabular problems and with function approximation.
- [[Offline reinforcement learning theory]] — what can be learned from a fixed dataset of transitions, and how much of the states and actions the data has to cover.
- [[Imitation learning theory]] — learning a policy from demonstrations, and how its errors compound over the horizon.
- [[Overestimation bias in Q-learning]] (phenomenon) — the maximum over noisy estimates of action values is biased upward, and bootstrapping passes the bias on.
- [[Loss of plasticity]] (phenomenon) — a network trained for long on a changing task loses the ability to learn new ones.
- [[Reward hacking]] (phenomenon) — policies that exploit flaws of the reward instead of doing the task.
- [[Goal misgeneralization]] (phenomenon) — out of distribution an agent keeps its capabilities and pursues a goal other than the one it was trained for.
- [[In-context reinforcement learning]] — a sequence model improves its policy within its context, by trial and error and with no change of its weights.

## Value-based methods

- [[Q-learning]] (rl-algorithm) — learns the optimal action values by bootstrapped updates.
- [[Deep Q-network]] (rl-algorithm) — Q-learning with a convolutional network, experience replay and a target network.
- [[Double DQN]] (rl-algorithm) — decouples the choice of action from its evaluation in the target.
- [[Dueling network]] (rl-algorithm) — separate streams for the state value and the advantages.
- [[Prioritized experience replay]] (rl-algorithm) — replays transitions in proportion to their temporal-difference error.
- [[Rainbow]] (rl-algorithm) — the combination of six extensions of DQN.
- [[Distributional reinforcement learning]] (rl-algorithm) — learns the distribution of returns, not only its mean.
- [[SARSA]] (rl-algorithm) — on-policy temporal-difference control.
- [[Quantile regression DQN]] (rl-algorithm) — distributional value learning by quantile regression.
- [[Implicit quantile networks]] (rl-algorithm) — distributional value learning that samples the quantile levels.
- [[Ape-X]] (rl-algorithm) — distributed prioritized experience replay.
- [[R2D2]] (rl-algorithm) — recurrent experience replay in distributed reinforcement learning.
- [[Agent57]] (rl-algorithm) — the first agent above the human baseline on all 57 Atari games.
- [[Retrace]] (rl-algorithm) — off-policy return estimation with truncated importance weights.
- [[Dueling DQN]] (rl-algorithm) — separate streams for the state value and the advantages.
- [[C51]] (rl-algorithm) — distributional reinforcement learning with a categorical return distribution.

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
- [[Natural policy gradient]] (rl-algorithm) — the policy gradient preconditioned by the Fisher information of the policy.
- [[Asynchronous advantage actor-critic]] (rl-algorithm) — A3C: actor-critic learners running asynchronously in parallel.
- [[ACER]] (rl-algorithm) — actor-critic with experience replay.
- [[ACKTR]] (rl-algorithm) — actor-critic with a Kronecker-factored trust region.
- [[Maximum a posteriori policy optimization]] (rl-algorithm) — MPO: policy improvement by an expectation-maximization step.
- [[V-MPO]] (rl-algorithm) — an on-policy variant of maximum a posteriori policy optimization.
- [[Phasic policy gradient]] (rl-algorithm) — separate phases for training the policy and the value function.

## Model-based and search

- [[AlphaZero]] (rl-algorithm) — self-play with Monte Carlo tree search guided by a policy and value network.
- [[MuZero]] (rl-algorithm) — tree search with a learned model of the dynamics, reward and value.
- [[Dreamer]] (rl-algorithm) — learning behaviour in the imagination of a learned world model.
- [[Decision Transformer]] (rl-algorithm) — reinforcement learning as sequence modelling conditioned on the return.
- [[Conservative Q-learning]] (rl-algorithm) — offline reinforcement learning with a penalty on the values of unseen actions.
- [[World models]] (rl-algorithm) — an agent that learns a compressed model of its environment and a controller inside it.
- [[PlaNet]] (rl-algorithm) — planning in the latent space of a learned dynamics model.
- [[DreamerV3]] (rl-algorithm) — the world-model agent that masters diverse domains with fixed hyperparameters.
- [[AlphaGo]] (rl-algorithm) — the Go program that combined policy and value networks with Monte Carlo tree search.
- [[EfficientZero]] (rl-algorithm) — a sample-efficient MuZero for Atari with 100 thousand steps.
- [[TD-MPC2]] (rl-algorithm) — temporal-difference learning for model-predictive control in a latent space.
- [[PETS]] (rl-algorithm) — probabilistic ensembles with trajectory sampling for model-based control.
- [[Model-based policy optimization]] (rl-algorithm) — MBPO: short model rollouts that augment the data of an off-policy learner.
- [[Monte Carlo tree search]] (rl-algorithm) — planning by sampled rollouts in a search tree.
- [[AlphaGo Zero]] (rl-algorithm) — AlphaGo learned from self-play alone, 2017.
- [[Gumbel MuZero]] (rl-algorithm) — policy improvement by planning with Gumbel sampling.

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
- [[Reinforcement learning from AI feedback]] (rl-algorithm) — RLAIF: preferences labelled by a model, as in Constitutional AI.
- [[ORPO]] (rl-algorithm) — odds-ratio preference optimization, without a reference model.
- [[ReMax]] (rl-algorithm) — REINFORCE with the reward of the greedy output as its baseline.
- [[Dr GRPO]] (rl-algorithm) — GRPO without its length and standard-deviation normalizations.
- [[CISPO]] (rl-algorithm) — clipped importance-sampling policy optimization, from MiniMax-M1.
- [[Self-play fine-tuning]] (rl-algorithm) — SPIN: a model trained to tell its own outputs from human data.
- [[Self-taught reasoner]] (rl-algorithm) — STaR: fine-tuning on the model's own rationales that reach correct answers.
- [[Process reward model]] (rl-algorithm) — a reward model that scores each step of a solution.
- [[Best-of-N sampling]] (rl-algorithm) — the highest-scoring of N samples under a reward model.
- [[Constitutional AI]] (rl-algorithm) — training a harmless assistant from AI feedback guided by a list of principles.
- [[Outcome reward model]] (rl-algorithm) — a reward model that scores only the final answer.
- [[Rejection sampling fine-tuning]] (rl-algorithm) — fine-tuning on the model's own samples that pass a check.
- [[STaR]] (rl-algorithm) — the self-taught reasoner, which bootstraps reasoning from its own correct rationales.

## Environments

- [[Arcade Learning Environment]] (environment) — Atari 2600 games as a benchmark of reinforcement learning from pixels.
- [[MuJoCo locomotion tasks]] (environment) — simulated robots with continuous control.
- [[DeepMind Control Suite]] (environment) — continuous control tasks on MuJoCo with a standard reward.
- [[Procgen Benchmark]] (environment) — procedurally generated games that measure generalization.
- [[Go]] (environment) — the board game as an environment of self-play.
- [[StarCraft II Learning Environment]] (environment) — the real-time strategy game as an environment.
- [[NetHack Learning Environment]] (environment) — the procedurally generated dungeon game as an environment.
- [[Classic control tasks]] (environment) — cart-pole, mountain car, acrobot and pendulum.
- [[OpenAI Gym]] (environment) — the common interface and set of environments for reinforcement learning.
- [[Meta-World]] (environment) — fifty robotic manipulation tasks for multi-task and meta reinforcement learning.
- [[Crafter]] (environment) — an open-world survival game for evaluating general agents.
- [[MiniGrid]] (environment) — small grid worlds with partial observation.
- [[Google Research Football]] (environment) — a football simulator for reinforcement learning.
- [[Chess]] (environment) — the board game as an environment of AlphaZero.
- [[ViZDoom]] (environment) — first-person shooter environments built on Doom.
- [[DeepMind Lab]] (environment) — three-dimensional navigation and puzzle environments.
- [[Hanabi Learning Environment]] (environment) — the cooperative card game as a benchmark of multi-agent reasoning.
- [[Atari 100k]] (environment) — the Atari benchmark with 100,000 interaction steps.
- [[BabyAI]] (environment) — grid worlds with instructions in a synthetic language.
- [[D4RL]] (environment) — datasets for deep data-driven reinforcement learning.

## Offline reinforcement learning

- [[Batch-constrained Q-learning]] (rl-algorithm) — BCQ: Q-learning restricted to actions near those of the data.
- [[Implicit Q-learning]] (rl-algorithm) — offline Q-learning by expectile regression without querying unseen actions.
- [[TD3-BC]] (rl-algorithm) — TD3 with a behaviour-cloning term, a minimal offline method.
- [[Advantage-weighted regression]] (rl-algorithm) — policy learning by regression weighted by the exponentiated advantage.
- [[Behavior cloning]] (rl-algorithm) — supervised learning of the actions in demonstrations.
- [[AWAC]] (rl-algorithm) — advantage-weighted actor-critic for offline-to-online learning.
- [[Trajectory Transformer]] (rl-algorithm) — offline reinforcement learning as sequence modeling with beam search.
- [[Diffusion policy]] (rl-algorithm) — a policy that generates actions by denoising diffusion.

## Exploration

- [[Random network distillation]] (rl-algorithm) — an exploration bonus from the error of predicting a fixed random network.
- [[Intrinsic curiosity module]] (rl-algorithm) — an exploration bonus from the error of a learned forward model.
- [[Never Give Up]] (rl-algorithm) — episodic and lifelong novelty combined into an exploration bonus.
- [[Go-Explore]] (rl-algorithm) — exploration by returning to promising states and exploring from them.
- [[Epsilon-greedy exploration]] (rl-algorithm) — acting at random with a small probability.
- [[Upper confidence bound]] (rl-algorithm) — optimism in the face of uncertainty in bandits.
- [[Thompson sampling]] (rl-algorithm) — acting by sampling from the posterior over models.
- [[Count-based exploration]] (rl-algorithm) — bonuses that decrease with the visit count of a state.
- [[Bootstrapped DQN]] (rl-algorithm) — deep exploration with an ensemble of value heads.
- [[Noisy networks]] (rl-algorithm) — exploration by learned noise in the weights.
