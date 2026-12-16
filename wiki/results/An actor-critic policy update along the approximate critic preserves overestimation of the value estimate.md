---
type: result
summary: For an actor-critic method that updates its policy along the approximate critic, a small enough learning rate and a value estimate at least the true value at the true policy make the updated policy's value estimate at least its true value.
rigor: heuristic
provenance: published
source: "[[fujimoto2018addressing]]"
locator: "Section 4.1, Equations 4 to 7, and Figure 1"
assumes: ["[[Deep deterministic policy gradient]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
shows: ["[[Overestimation bias in Q-learning]]"]
about: ["[[Overestimation bias in Q-learning]]"]
review: draft
---

Let the policy of an actor-critic method be updated along the deterministic policy gradient with an approximate critic $Q_\theta$, and let $\pi_{\text{approx}}$ and $\pi_{\text{true}}$ be the policies one step of the update gives from the approximate critic and from the true value function $Q^\pi$, with the gradients normalized to unit norm. The source shows: if the gradient direction is a local maximizer, so that a small enough step raises the approximate value of $\pi_{\text{approx}}$ above that of $\pi_{\text{true}}$ and lowers the true value of $\pi_{\text{approx}}$ below that of $\pi_{\text{true}}$; and if the value estimate is at least the true value at the true policy, $\mathbb{E}[Q_\theta(s, \pi_{\text{true}}(s))] \ge \mathbb{E}[Q^\pi(s, \pi_{\text{true}}(s))]$, then for a small enough learning rate the value estimate of the updated policy is at least its true value,

$$\mathbb{E}\left[Q_\theta(s, \pi_{\text{approx}}(s))\right] \ge \mathbb{E}\left[Q^\pi(s, \pi_{\text{approx}}(s))\right].$$

Overestimation, once present in the estimate, is therefore reproduced by the policy update itself; the source notes that without normalized gradients the same conclusion holds under slightly stricter conditions, examined in its supplementary material. The statement is about the value estimate of the current policy under a deterministic policy gradient, not about the maximum over actions of a [[Q-learning]] target.

> [!notation]
> - $Q_\theta(s,a)$ — the action-value function of an actor-critic method: $Q_\theta(s,a)$ is the approximate critic, the action-value network, and $Q^\pi(s,a)$ the true value function of the current policy that the update is compared with.
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $\pi_{\text{approx}}$, $\pi_{\text{true}}$ — the policies one step of the deterministic policy gradient gives from the approximate critic and from the true value function.

```quote
If in expectation the value estimate is at least as large as the true value with respect to $\phi_{true}$, $\mathbb{E}\left[Q_{\theta}\left(s,\pi_{\textnormal{true}}(s)\right)\right]\geq\mathbb{E}\left[Q^{\pi}\left(s,\pi_{\textnormal{true}}(s)\right)\right]$, then Equations (5) and (6) imply that if $\alpha<\min(\epsilon_{1},\epsilon_{2})$, then the value estimate will be overestimated: $\mathbb{E}\left[Q_{\theta}(s,\pi_{\textnormal{approx}}(s))\right]\geq\mathbb{E}\left[Q^{\pi}(s,\pi_{\textnormal{approx}}(s))\right]$.
```

## Remarks

- The two prerequisites are local: the gradient direction has to be a local maximizer, so that equations (5) and (6) hold, and the estimate has to be at least the true value at the true policy, the premise of equation (7). The source states both as assumptions and does not prove that either holds during training.
- The source measures the phenomenon on [[Deep deterministic policy gradient|DDPG]]: it plots the average value estimate over 10,000 states against an estimate of the true value, obtained from the average discounted return over 1,000 episodes following the current policy from states sampled from the replay buffer, on Hopper-v1 and Walker2d-v1 over 1 million time steps, and finds "a very clear overestimation bias" from the learning procedure (Figure 1).
- The source raises the feedback loop as a concern, not as a measured or proved effect: overestimation may develop into a more significant bias over many updates if left unchecked, and an inaccurate value estimate may lead to poor policy updates, in which suboptimal actions might be highly rated by the suboptimal critic, reinforcing the suboptimal action in the next policy update.