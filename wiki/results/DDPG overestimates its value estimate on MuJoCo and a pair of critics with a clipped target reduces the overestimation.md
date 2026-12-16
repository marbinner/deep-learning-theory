---
type: result
summary: On Hopper-v1 and Walker2d-v1 a very clear overestimation bias occurs in the value estimate of DDPG, the actor-critic Double DQN and Double Q-learning targets reduce but do not remove it, and the clipped target greatly reduces it.
rigor: empirical
provenance: published
source: "[[fujimoto2018addressing]]"
locator: "Section 4.1, Figure 1; Section 4.2, Figure 2"
assumes: ["[[Deep deterministic policy gradient]]", "[[Twin delayed DDPG]]", "[[MuJoCo locomotion tasks]]"]
unreported: [initialization, objective, regime]
shows: ["[[Overestimation bias in Q-learning]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Overestimation bias in Q-learning]]"]
review: draft
---

On the MuJoCo tasks Hopper-v1 and Walker2d-v1, the value estimate of [[Deep deterministic policy gradient|DDPG]] — the average estimate over 10,000 states, compared with an estimate of the true value from the average discounted return over 1,000 episodes following the current policy — runs above the estimate of the true value from the learning procedure itself, which the source calls a very clear overestimation bias. The actor-critic adaptations of Double Q-learning reduce the overestimation but do not remove it: the actor-critic Double DQN, which evaluates the current policy with a target critic, suffers from a similar overestimation as DDPG, because with the slow-changing policy the current and target networks are too similar to make an independent estimation, and a pair of independently trained critics is more effective but still leaves overestimation, which the source shows is not sufficient experimentally. The clipped double Q-learning target of [[Twin delayed DDPG|TD3]], the minimum of the two target critics' values of the action chosen by the current actor, greatly reduces the overestimation by the critic; the source says this target cannot introduce any additional overestimation over the standard Q-learning target, at the price of an underestimation bias the update may induce, which the source judges far preferable, because the value of underestimated actions will not be explicitly propagated through the policy update.

```quote
We measure the overestimation bias in Figure 2, which demonstrates that the actor-critic Double DQN suffers from a similar overestimation as DDPG (as shown in Figure 1). While Double Q-learning is more effective, it does not entirely eliminate the overestimation. We further show this reduction is not sufficient experimentally in Section 6.1.
```

## Method

The source measures the overestimation bias as the difference between the average value estimate over 10,000 states and an estimate of the true value, the latter computed as the average discounted return over 1,000 episodes following the current policy, starting from states sampled from the replay buffer, over 1 million time steps of learning on Hopper-v1 and Walker2d-v1 (Figures 1 and 2). The clipped target is compared with the DDPG critic, the actor-critic Double DQN target and the pair-of-critics Double Q-learning target on the same two tasks.

## Remarks

- The measurement of the true value is itself an estimate from finite episodes, and the source does not report its variance or the seeds beyond the shaded regions of its figures.
- The claim that the clipped target "cannot introduce any additional overestimation" is the source's argument from the minimum of the two estimates, not a theorem about the trained critics; the convergence result the source proves is for tabular clipped double Q-learning in a finite MDP (Appendix A, Theorem 1), not for the networked algorithm.
- The source reports no domain beyond these two MuJoCo tasks for the overestimation measurements; its performance evaluation covers seven MuJoCo tasks (Section 6.1).