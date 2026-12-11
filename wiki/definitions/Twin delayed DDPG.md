---
type: definition
kind: procedure
family: rl-algorithm
aliases: [TD3]
summary: "An off-policy actor-critic algorithm for continuous action spaces that changes deep deterministic policy gradient by taking the smaller of two critics' targets, delaying the policy updates and smoothing the target policy."
axis: algorithm
source: "[[fujimoto2018addressing]]"
locator: "Section 6, Algorithm 1"
variant-of: "[[Deep deterministic policy gradient]]"
built-from: "[[Q-learning]]"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: continuous
review: draft
---

**Twin delayed DDPG** (TD3) is an off-policy actor-critic algorithm for continuous action spaces that makes three changes to [[Deep deterministic policy gradient|DDPG]] to limit the overestimation and the accumulation of error in the action-value estimate: clipped double Q-learning, which keeps a pair of critics and a single actor and takes the smaller of the two critics' target values; delayed policy updates, which update the actor and the target networks only every $k$ updates of the critics; and target policy smoothing, which adds clipped noise to the action that the target actor chooses. With $s_t$ a state, $a_t$ an action, $r_t$ the reward, $\gamma$ the discount factor, $\mu(s_t\mid\omega)$ the deterministic policy with parameters $\omega$, $Q_1$ and $Q_2$ the two critics with parameters $\psi_1$ and $\psi_2$, and a prime marking a target network, a minibatch of transitions $(s_t,a_t,r_t,s_{t+1})$ drawn from the replay memory gives the target

$$z_t = r_t + \gamma \min_{i=1,2} Q_i'\bigl(s_{t+1}, \mu'(s_{t+1}\mid\omega') + \nu_t\bigr), \qquad \nu_t \sim \operatorname{clip}\bigl(\mathcal{N}(0,\varsigma^2), -c, c\bigr),$$

to which both critics are fitted by the squared error $\mathcal{L}(\psi_i)=\mathbb{E}\bigl[(z_t-Q_i(s_t,a_t\mid\psi_i))^2\bigr]$, the expectation being over a minibatch drawn from the replay memory. Every $k$ updates of the critics, the actor follows the deterministic policy gradient with respect to the first critic,

$$\nabla_\omega J \approx \mathbb{E}\Bigl[\nabla_a Q_1(s_t,a\mid\psi_1)\big|_{a=\mu(s_t\mid\omega)}\,\nabla_\omega\mu(s_t\mid\omega)\Bigr],$$

and the target networks track the learned ones, $\psi_i'\leftarrow\tau\psi_i+(1-\tau)\psi_i'$ and $\omega'\leftarrow\tau\omega+(1-\tau)\omega'$, with $\tau\ll1$. As in DDPG, exploration is added to the deterministic policy as noise, $a_t=\mu(s_t\mid\omega)+\xi_t$.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $\mu$ — the deterministic policy: a function from a state to an action.
> - $Q$ — the action-value function: the expected return after an action in a state and then following the policy.
> - $\omega$ — the parameters of the actor network.
> - $\psi$ — the parameters of the critic network.
> - $J$ — the expected return from the start distribution that the actor maximizes.
> - $z$ — the target value of the critic for transition $i$ of the minibatch.
> - $\tau$ — the rate at which the target networks follow the learned networks.
> - $\xi_t$ — the exploration noise added to the action at step $t$.
> - $\nu_t$ — the noise added to the action of the target actor at step $t$.
> - $\varsigma$ — the standard deviation of that noise.
> - $c$ — the half-width of the interval to which that noise is clipped.
> - $\operatorname{clip}$ — the projection of its first argument onto the interval given by its other two.

```quote
We present the Twin Delayed Deep Deterministic policy gradient algorithm (TD3), which builds on the Deep Deterministic Policy Gradient algorithm (DDPG) (Lillicrap et al., 2015) by applying the modifications described in Sections 4.2, 5.2 and 5.3 to increase the stability and performance with consideration of function approximation error. TD3 maintains a pair of critics along with a single actor. For each time step, we update the pair of critics towards the minimum target value of actions selected by the target policy: [...] Every $d$ iterations, the policy is updated with respect to $Q_{\theta_{1}}$ following the deterministic policy gradient algorithm (Silver et al., 2014). TD3 is summarized in Algorithm 1.
```

## Remarks

- The source writes the actor as `π_φ` with parameters `φ`, the critics as `Q_{θ_1}` and `Q_{θ_2}` with parameters `θ_1` and `θ_2`, their targets with primes, the target of the critic as `y`, the delay as `d`, and the standard deviation of the target noise as `σ`; this note writes the actor's parameters $\omega$ and the critics' $\psi_1$ and $\psi_2$, the target $z_t$, the delay $k$ (because $d$ is the wiki's input dimension) and the noise's standard deviation $\varsigma$, and gives $\mathcal{N}$ the variance $\varsigma^2$, as the wiki's notation does.
- The source calls the rule of the critic clipped double Q-learning: the target takes the minimum of the two target critics' values, and both critics are fitted to the same target because a single actor is optimized with respect to the first critic (Section 4.2); in Section 6 the action in the target is the noisy action of the target actor (Equation 15).
- The implementation of the source uses two hidden layers of 400 and 300 units with ReLU for both networks and a tanh unit after the actor's output, [[Adam]] with learning rate $10^{-3}$ for both, a minibatch of 100 transitions, a discount factor of 0.99, Gaussian noise of standard deviation 0.2 clipped to $(-0.5,0.5)$ for the target policy, a policy update every $k=2$ critic updates, and target networks updated at $\tau=0.005$ (Section 6.1, Table 3). It also clips the target noise to the range of the possible actions, and sets the target to the reward at a transition that ends the episode in a failure state before the maximum horizon (Appendix D).
- The source says the algorithm builds on Double Q-learning (Van Hasselt, 2010), which the wiki has no entry for, so the note names [[Q-learning]] in `built-from`.
- The properties `world-model: false`, `trust-region: none` and `baseline: none` record what Algorithm 1 specifies: it learns no model of the environment, keeps no step close to the previous policy, and subtracts no baseline from the action value in the actor's update. `on-policy: false` is the source's own description: the transitions are drawn from a replay buffer and the exploration is off-policy (Section 3 and Section 6.1).
- The convergence theorem of the source is for tabular clipped double Q-learning in a finite MDP (Appendix A, Theorem 1), not for TD3 with neural networks.
