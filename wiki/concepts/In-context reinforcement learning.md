---
type: concept
summary: "A pretrained sequence model improves its policy on a new task by conditioning on its interaction history, with its weights fixed."
home:
  - "[[Reinforcement learning]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]", "[[Reinforcement learning]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A pretrained sequence model can learn to act on a new task from its own experience in context, with no parameter updates, and supervised pretraining on learning histories or optimal decisions produces such in-context reinforcement learning.

**In-context reinforcement learning** (ICRL) is the behaviour of an agent that is pretrained once and then adapts to a new decision task by conditioning its policy on a context of transitions or episodes from that task, while its network parameters stay fixed. The context may hold an episode's observations, actions and rewards, a dataset of transitions from the task, or demonstrations; the forward pass processes the context and returns actions, and performance improves as relevant information accumulates. The survey by [[moeini2025survey]] calls this behaviour in-context reinforcement learning and calls the improvement of performance with the accumulated task-related context *in-context improvement*; the property is stated separately below. The behaviour is the reinforcement-learning case of [[In-context learning]], where the prompt carries examples from a task rather than text, and it is posed as an alternative to training a separate policy for every task.

## Intuition

An ordinary reinforcement-learning agent learns in its weights: its parameters change as it interacts with a task, and after training they encode what it learnt. An in-context agent instead treats its interaction history as input. The same pretrained network reads the recent observations, actions and rewards, together with the current observation, and produces the next action; as the history fills with evidence about the task's rewards and transitions, the action distribution changes even though the network has not been updated. If the network was trained well enough, the change in its actions looks like the learning of an algorithm: exploration, credit assignment across episodes, and improvement with experience.

Two supervised routes to this behaviour are studied in the sources. [[Algorithm distillation]] collects learning histories from a source reinforcement-learning algorithm, runs it on many tasks until it converges, and trains a causal sequence model by negative log-likelihood to predict the algorithm's actions from the preceding history. On a new task the model's forward pass is then driven by its own experience, and the question is whether it behaves like the source algorithm. [[Decision-pretrained transformer|Decision-pretrained transformers]] instead train a causal transformer to predict an optimal action of a task from a query state and an in-context dataset of transitions; at test time the model conditions on an interaction history and chooses actions. The first route teaches the model to imitate an algorithm's learning trajectory, and the second teaches it to act optimally given data about the task.

![[Algorithm distillation]]

![[Decision-pretrained transformer]]

In both routes the context carries task-related information: the survey defines in-context improvement conditional on the context consisting of information related to the task, and separately describes the hypothesis that the forward pass implements an RL algorithm that learns from the context ([[moeini2025survey]]).

![[In-context improvement]]

## The smallest model that shows it

Two small settings make the mechanism precise. The first is a stochastic linear bandit. The actions are vectors, the reward of an action is its inner product with an unknown parameter vector plus zero-mean noise, and a policy chooses actions step by step. An algorithm such as LinUCB maintains a ridge-regression estimate and an upper confidence bound for each action; [[lin2023transformers]] ask whether a transformer can implement such a bandit algorithm in its forward pass and whether supervised pretraining on its trajectories learns it. A decoder-based transformer with masked ReLU attention can compute the ridge regression and the confidence bounds in its layers, and approximate the log-probability of the soft version of LinUCB on every action and step to any tolerance. This is a setting in which the context is a trajectory of state-action-reward triples and the forward pass implements a known online learning algorithm.

The second setting strips the problem to policy evaluation in a finite Markov reward process with a fixed policy. Here the agent's task is to estimate the value function of each state, and the natural temporal-difference update modifies a weight vector step by step. [[wang2025towards]] construct an in-context temporal-difference parameter set for a linear transformer: with a prompt that lists all states, their discounted expected next features and their rewards, the layers of the transformer perform iterations of a batched temporal-difference update, and the readout is the value prediction at a query state. This setting shows exactly what it means for a forward pass to implement an algorithm: the layer index plays the role of the algorithm's iteration.

![[Discounted Markov reward process]]

## Formal statement

The formal results fall into two parts: a general statistical analysis of supervised pretraining with a chosen expert algorithm, and a sharper account of decision-pretrained transformers and of linear transformers for policy evaluation.

### Supervised pretraining imitates an expert algorithm

[[lin2023transformers]] place algorithm distillation and decision-pretrained transformers in one framework. The pretraining set consists of offline trajectories from tasks drawn from a prior, each augmented with actions from an expert algorithm; the learned algorithm maximizes the log-likelihood of those actions over an algorithm class. The expert can depend on the whole trajectory and the environment, which covers learning histories whose expert is a context algorithm (algorithm distillation) and experts that output optimal actions (decision-pretrained transformers). Under approximate realizability of the expert algorithm by the class and ordinary reward bounds, the learned algorithm imitates the reduced expert algorithm, with error controlled by the covering number of the class and the ratio of the expert's trajectory distribution to the data-collecting algorithm's distribution.

![[Supervised pretraining imitates the reduced expert algorithm with a reward gap bounded by covering number and distribution ratio]]

The paper then shows that a transformer with masked ReLU attention can realize soft LinUCB in a bounded stochastic linear bandit, and combines the construction with the statistical bound to obtain regret guarantees for the pretrained transformer. Analogous constructions are given for Thompson sampling in linear bandits and for soft UCB-VI in tabular Markov decision processes ([[lin2023transformers]]).

![[Transformers with masked ReLU attention approximate soft LinUCB]]

### Decision-pretraining and posterior sampling

[[lee2023supervised]] prove that the online behaviour of a decision-pretrained transformer can equal that of posterior sampling. The statement needs a history-dependent modification of pretraining: the model predicts the optimal action of a query state given also a history of states and optimal actions from the same task. If the pretraining distributions have sufficient support for the pretraining conditional probabilities to be well defined ([[Sufficient support of the pretraining distributions]]), if the in-context dataset is compliant, meaning each action depends only on the history and current state and not on the task beyond what is observed, and if the learned model matches the pretraining conditional distribution exactly, then the trajectories it generates in any task have the same distribution as those of posterior sampling with the task prior.

![[DPT under history-dependent pretraining matches posterior sampling]]

### Linear transformers and temporal-difference updates

The policy-evaluation analysis of [[wang2025towards]] gives an explicit parameterization of a linear transformer whose layers implement temporal-difference updates on the context. Under ergodic transition dynamics, a finite state space and a prompt that enumerates all states and their expected next features, the prediction of the in-context temporal-difference parameters converges to the true value of the query state as the depth tends to infinity.

![[In-context temporal-difference parameters converge to the true value of a query state]]

The same parameters are also a minimizer of the pretraining objective that the paper studies. That objective is the norm of the expected temporal-difference update, and for the looped sparse parameter space, where all layers share one pair of weights, the norm vanishes in the depth limit.

![[In-context temporal-difference parameters minimize the expected update loss in the depth limit]]

## Evidence and limits

On the empirical side, [[laskin2022incontext]] evaluate algorithm distillation on an adversarial bandit, two partially observable Dark Room tasks, Dark Key-to-Door and a pixel-based DMLab Watermaze. The distilled transformer improves its policy within its context, with fixed parameters, across all these environments and is more data-efficient than the source algorithm whose histories it was trained on, although the source reaches slightly higher asymptotic performance. The paper also measures how much context is needed: on Dark Room, near-optimal in-context learning appears with multi-episodic contexts of about two to four episodes, while a context about one episode long shows only initial signs.

![[Algorithm distillation improves its policy in context without parameter updates]]

![[Multi-episode context is needed for Algorithm Distillation to learn in context]]

[[lee2023supervised]] test decision-pretrained transformers on five-armed bandits. Offline, the transformer matches Thompson sampling and exceeds empirical-mean and lower-confidence-bound baselines; used online by sampling actions, it matches the cumulative regret of UCB and Thompson sampling despite not being trained to explore, and its performance persists under reward noise of unseen scale. The same paper reports linear-bandit experiments (Section 4) and Dark Room experiments (Section 5.2), and the theorem above is the paper's explanation of the online behaviour.

![[Decision-pretrained transformers match Thompson sampling offline and UCB online in five-armed bandits]]

The limits are set by the sources. The empirical results are on relatively small tasks and one family of sequence architectures; they show that a trained forward pass improves with context, not that it executes an identified optimal algorithm, and the reported data-efficiency comparison is against the source algorithms the papers chose. On the theory side, [[lin2023transformers]] state their general bound for an arbitrary algorithm class and reward bound, but the transformer approximation is an existence construction with masked ReLU attention, and the paper's limitations note that the distribution ratio can grow exponentially with the horizon and that the statistical bound covers only the pretraining distribution (Appendix A). [[lee2023supervised]] assume sufficient support of the pretraining distributions, exact fit of the pretraining conditional distribution and a history-dependent pretraining distribution; for bandits the history is empty, and for Markov decision processes the original pretraining is an approximation to the history-dependent one. [[wang2025towards]] analyse policy evaluation rather than control, restrict to linear attention, require a finite state space and a prompt that enumerates all states and expected next features, and do not establish whether gradient-based pretraining converges to those parameters; the paper reports pretrained transformers producing the in-context temporal-difference parameters and speculates that the weights converge to the same place with multi-task TD and MC (Section 6.2). The two theorems of [[wang2025towards]] are asymptotic in depth; the paper's experiments are finite-depth measurements on Boyan's chain.

The survey by [[moeini2025survey]] places these works among the two pretraining families it calls supervised pretraining and reinforcement pretraining, and lists the diversity of tasks and pretraining methods in the area; it does not report new theorems or experiments of its own. The theory notes on this page state the guarantees for particular classes of tasks and models, and each result names in its note what it does not cover.

## Relation to other ideas

- [[In-context learning]] is the general phenomenon of adapting from a prompt without weight updates. Supervised pretraining of a sequence model on task-generated data is the reinforcement-learning analogue of pretraining a model to learn function classes in context; the [[In-context learning (definition)|definition of in-context learning]] fixes the supervised version.
- [[Transformers]] and [[linear attention model (definition)|linear attention]] are the architectures in the constructions and experiments. [[Looped transformer (definition)|Looped transformers]] are the special case in which all layers share weights, as in the policy-evaluation theorem of [[wang2025towards]].
- [[Thompson sampling]] and [[Regret of an online optimizer|regret]] are the online-learning quantities that appear in the bandit results: [[lin2023transformers]] bound the regret of supervised-pretrained transformers against bandit algorithms, and [[lee2023supervised]] compare decision-pretrained transformers with Thompson sampling and UCB.
- [[Supervised imitation of an expert]] is the plain prediction setting that algorithm distillation and decision pretraining extend to sequential decisions: the label is an expert action, but the input is a trajectory or an interaction history and the learned object is a policy or bandit algorithm.
- [[In-context reinforcement learning]] is also related to the problem of [[In-context versus in-weights learning]]: the question is whether behaviour on a new task comes from the task information in the context or from knowledge stored in the weights.
