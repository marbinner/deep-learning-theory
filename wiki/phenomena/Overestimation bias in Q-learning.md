---
type: phenomenon
summary: "The maximum over noisy estimates of action values is biased upward, and bootstrapping passes the bias on."
home:
  - "[[Phenomena]]"
  - "[[Reinforcement learning]]"
prerequisites: ["[[Q-learning]]", "[[Discounted Markov decision process]]"]
frameworks: []
models: []
status: established
review: draft
---

> [!claim]
> When action-value estimates contain errors that are on average zero but not all zero, the maximum over the estimates that [[Q-learning]]'s target takes sits above the true value by at least the square root of the mean squared error of the estimates over one less than the number of actions, and bootstrapping propagates the overestimations through the value estimates.

**Overestimation bias in Q-learning** is the upward bias of the value estimates that [[Q-learning]] learns when its target takes the maximum over action values that are themselves estimated with error. Q-learning's overestimations were first investigated by Thrun and Schwartz (1993), for errors uniform in an interval: [[vanhasselt2016deep]] summarizes their result as that with estimation errors uniform in an interval of half-width $\varepsilon$, each target is overestimated by at most $\gamma\varepsilon\frac{M-1}{M+1}$ for $M$ actions. Van Hasselt, Guez and Silver (2016) unified the earlier explanations — insufficiently flexible function approximation and environmental noise — into one result: estimation errors of any source can drive on-average-correct estimates up, so their maximum is overestimated (the text around Theorem 1 of their paper, which the theorem states as a lower bound for estimates of any source); the lower bound itself decreases with the number of actions, which the source calls an artifact of asking for a lower bound, while the overoptimism typically increases with the number of actions. It matters because a policy selects actions by these estimates, and because the estimates are bootstrapped — the target of one update is built from the estimates of earlier updates — so the bias does not stay in one update but is passed on to every state whose value is built from it. The phenomenon is not an artifact of deep networks or of deep reinforcement learning: it is a property of the maximization step over noisy estimates, and it appears whenever that step runs, at a state whose true optimal action values are all equal, on estimates that are on average correct but not all correct. The source shows it in settings as different as polynomial approximation and deep networks.

> [!notation]
> - $\varepsilon$ — the half-width of the interval in which the estimation errors are uniform, as [[vanhasselt2016deep]] writes it; the wiki reserves $\varepsilon$ for the probability of a random action in the behaviour policy ([[Deep Q-network]]), which does not appear here.
> - $\gamma$ — the discount factor of the return, as [[Q-learning]] declares it; this page uses it in the target of the [[Q-learning]] update and in the bound of Thrun and Schwartz (1993) that [[vanhasselt2016deep]] summarizes.
> - $M$ — the number of actions of the state; the source writes it `m`, which the wiki reserves for a width, so this page writes it $M$.
> - $r$ — the reward received on a transition, as [[Q-learning]] declares it; the two RL definitions the page embeds give $r$ slightly different wording, and this is the sense the page means.
> - $s$, $a$ — a state of the environment and an action, as [[Q-learning]] declares them; the two RL definitions the page embeds give them slightly different wording, and this is the sense the page means.
> - $Q$ — the action-value estimate, as [[Q-learning]] declares it; the two RL definitions the page embeds give $Q$ slightly different wording, and this is the sense the page means.

## The phenomenon

Two sources measure the phenomenon with learned networks, in two settings. The first trains a [[Deep Q-network|deep Q network]] on Atari games and compares the value estimates of the learned greedy policy with the actual discounted returns of that policy:

![[Deep Q-learning overestimates the value of its greedy policy on all 49 tested Atari games]]

The second measures the value estimate of an actor-critic method against an estimate of the true value while it learns on continuous-control tasks, and shows that the policy update itself reproduces an overestimation that is already in the estimate:

![[DDPG overestimates its value estimate on MuJoCo and a pair of critics with a clipped target reduces the overestimation]]

![[An actor-critic policy update along the approximate critic preserves overestimation of the value estimate]]

Together the three results say that the bias is not confined to one algorithm or one domain: it appears with a value network trained by bootstrapped regression on discrete games, and with an actor-critic pair trained on continuous control, where the source shows that the policy update induces an overestimation of the value estimate.

## The smallest model that shows it

The smallest setting that shows the bias is a single state with several actions and no learning at all: value estimates of the actions of a state whose true optimal action values are all equal, all on average equal to the true value, are maximized once, and the maximum is above the true value whenever the estimates are not all correct. The source proves the bound and shows it is tight by an example:

![[Maximum of on-average-correct action-value estimates overestimated by at least root mean squared error over square root of action count minus one]]

For one particular distribution of the errors — independent and uniform — the bias can be computed exactly, and it grows with the number of actions towards one:

![[Independent uniform estimation errors overestimate the maximum by M minus 1 over M plus 1]]

The two theorems are about one state and one round of estimates; they say nothing about what bootstrapping does over learning. The bias in a learned value function is this one-state effect compounded — both sources describe the propagation, without proving it: [[vanhasselt2016deep]] says that bootstrapping off overoptimistic action values causes the overestimations to propagate throughout the estimates, and [[fujimoto2018addressing]] says that even initially zero-mean error can cause value updates to result in a consistent overestimation bias, which is then propagated through the Bellman equation.

## Explanations

The source gives one mechanism, and it has two parts.

The first part is the maximization step itself. The target of a [[Q-learning]] update is $r + \gamma \max_a Q(s', a)$, and the maximum of a set of noisy estimates prefers the overestimated to the underestimated action: an action whose estimate happens to be high is selected more often than an action whose estimate happens to be low, so the selected action's estimate is on average higher than the true value of the best action. The lower bound of [[Maximum of on-average-correct action-value estimates overestimated by at least root mean squared error over square root of action count minus one]] makes this precise: the selected estimate exceeds the true value by at least the square root of the mean squared error of the estimates divided by one less than the number of actions, and this bound is attained. The bound does not depend on how the errors arise — environmental noise, function approximation, non-stationarity — nor on their being independent across actions.

The second part is bootstrapping. The target of one update is built from the estimates of the previous update. [[vanhasselt2016deep]] says that overestimation combined with bootstrapping propagates the overestimations throughout the estimates, and that overestimation errors will differ for different states and actions, so that the propagation carries wrong relative information about which states are more valuable than others; the source gives this as its explanation of why the bias harms the learned policy, though it does not measure the propagation itself. The actor-critic source says that even initially zero-mean error can cause value updates to result in a consistent overestimation bias, which is then propagated through the Bellman equation, and describes a feedback loop in which suboptimal actions might be highly rated by a suboptimal critic, reinforcing the suboptimal action in the next policy update.

The two sources answer the question of whether the bias can be removed by making the two estimates independent differently, because they study different settings. [[vanhasselt2016deep]] shows that the Double Q-learning estimate — which evaluates the action selected by one estimate with an independent second estimate — has zero lower bound on its absolute error under the theorem's conditions, and that the learning curves of Double DQN — the same idea with a target network in place of the second estimate — in the Atari experiments are much closer to the true value than those of DQN. [[fujimoto2018addressing]] finds that in the actor-critic setting the same adaptation is not enough: the current and target networks are too similar to make an independent estimation, and a pair of independently trained critics reduces but does not remove the overestimation, which the source shows is not sufficient experimentally. Both sources connect reducing the overestimation with a better policy: Double DQN leads to much better performance on several games, and the actor-critic source writes that subduing the overestimations is an effective measure to improve performance.

## How robust is it?

The bias is robust in the sense that it appears in every setting the sources measure it in, but its size and its harm vary.

- It appears wherever the maximization step runs, at a state whose true optimal action values are all equal, on estimates that are on average correct but not all correct. The source observed it in all 49 Atari games tested, albeit in varying amounts, and the second source observes it on two MuJoCo tasks; Theorem 1 holds at a state whose true optimal action values are all equal, for any estimates that are on average correct and not all correct, so no assumption on the source of the errors is needed, while Theorem 2 additionally assumes the errors are independent and uniform.
- More typically its size grows with the number of actions: the source's Figure 1 shows the overoptimism of a single Q-learning update increasing with the number of actions for independent standard normal errors, and the exact expectation for uniform errors, $\frac{M-1}{M+1}$, grows with the number of actions towards one. The lower bound decreases with the number of actions, which the source calls an artifact of asking for a lower bound.
- Its harm is not uniform. The source notes that overoptimism does not always adversely affect the learned policy: deep Q-learning achieves optimal behavior in Pong despite slightly overestimating the policy value, and the introduction explains that if all values were uniformly higher the relative action preferences would be preserved and the resulting policy would not be expected to be any worse. In practice, the source says, overestimation errors differ for different states and actions, and overestimation combined with bootstrapping then has the pernicious effect of propagating wrong relative information about which states are more valuable than others, directly affecting the quality of the learned policies.
- It is not the same as optimism in the face of uncertainty, which gives an exploration bonus to states or actions with uncertain values. The overestimations discussed here occur after updating, on estimates that look certain rather than uncertain, and the source calls this overoptimism in the face of apparent certainty; Thrun and Schwartz (1993) noted that these overestimations can impede learning an optimal policy, and the experiments confirm it: reducing the overestimations with Double DQN improves the policies.
- The fix is robust in the direction it points but not in its form. Double DQN brings the value estimates of the Atari experiments much closer to the true value and raises the median normalized score from 93.5% to 114.7%; in the actor-critic setting the analogous adaptation only reduces the overestimation, and the clipped minimum-of-two-critics target of [[Twin delayed DDPG|TD3]] greatly reduces it at the price of an underestimation bias the update may induce, which the source judges far preferable, because the value of underestimated actions will not be explicitly propagated through the policy update.

## What is not understood

- Whether the bias harms a given policy is not predicted by the theory. The theorems bound the bias in one update; they do not say when bootstrapping turns the bias into a suboptimal policy. The Atari source gives examples where it does — the score drops on Asterix and Wizard of Wor coincide with the rises in the estimates — and reports one game where the overestimations do not seem to harm performance (Pong); the actor-critic source raises it as a concern rather than an example: an inaccurate value estimate may lead to poor policy updates.
- What bootstrapping does to the bias over learning is not proved. Both sources describe the propagation of the bias — [[vanhasselt2016deep]] through bootstrapping, [[fujimoto2018addressing]] through the Bellman equation and the policy update — and the second source shows that an overestimation already in the estimate is preserved by the update under its assumptions, but neither proves that the bias grows, stays bounded, or decays over the course of learning in a trained network.
- Whether the bias can be removed entirely is answered differently in the two settings. In the discrete setting [[vanhasselt2016deep]] answers it affirmatively: its abstract says that whether overestimations can generally be prevented is answered affirmatively, and that Double DQN reduces the observed overestimations and leads to much better performance on several games. In the actor-critic setting [[fujimoto2018addressing]] finds that the same adaptation is not sufficient, and its convergence result for the clipped target is for tabular clipped double Q-learning in a finite [[Discounted Markov decision process|MDP]], not for the networked algorithm.
- The size of the bias in a learned value function is measured, not predicted. The sources measure the overestimation of the greedy policy's value against the actual discounted return, and of the actor-critic estimate against an estimate of the true value, but the theory they cite predicts the bias only in the one-state setting and for errors of a given distribution, not for the estimates of a trained network.