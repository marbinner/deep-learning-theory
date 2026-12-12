---
type: definition
kind: procedure
family: rl-algorithm
aliases: [MPO]
summary: "An off-policy actor-critic algorithm that alternates an E-step improving an auxiliary variational distribution under a hard KL constraint with an M-step fitting the policy to the samples it re-weights by the exponentiated action value."
axis: algorithm
source: "[[abdolmaleki2018maximum]]"
locator: "Section 3, Section 4, Equations (1)–(13)"
approach: actor-critic
on-policy: no
value-function: yes
world-model: no
trust-region: constraint
action-space: [discrete, continuous]
built-from: "[[Retrace]]"
review: draft
---

**Maximum a posteriori policy optimization** (MPO) is an off-policy actor-critic algorithm for reinforcement learning that improves its policy by an expectation-maximization alternation on the KL-regularized lower bound $\mathcal{J}(q, \mathbb{P}_\theta)$ on the likelihood of optimality of a trajectory (Equations 1–2): each iteration runs an E-step, which improves the bound with respect to an auxiliary variational distribution $q$, and an M-step, which updates the parametric policy $\mathbb{P}_\theta$ in a supervised learning step on the re-weighted state-action samples the E-step produces. The bound is built from a finite-horizon undiscounted reward formulation of a Markov decision process with states $s$, actions $a$ and rewards $r_t$, a trajectory $\tau$ drawn from the policy's trajectory distribution $p(\tau \mid \theta)$, and the event $\mathrm{O}$ of obtaining maximum reward, whose likelihood is modeled as $\mathbb{P}(\mathrm{O} \mid \tau) \propto \exp(\sum_t r_t / \alpha)$ at temperature $\alpha$. With $\theta_i$ the parameters of the policy at iteration $i$, the bound and the two steps of one iteration are, as the paper states them,

$$\mathcal{J}(q, \mathbb{P}_\theta) = \mathbb{E}_q\left[\sum_t r_t / \alpha\right] - \operatorname{KL}\bigl(q \,\Vert\, p(\tau \mid \theta)\bigr),$$

$$q_{i+1}(a \mid s) \propto \mathbb{P}_\theta(a \mid s, \theta_i)\,\exp\left(\frac{Q_{\theta_i}(s,a)}{\eta^\star}\right), \qquad \theta_{i+1} = \arg\max_\theta\; \mathbb{E}_{\mu_q(s)}\left[\mathbb{E}_{q_{i+1}(a \mid s)}\left[\log \mathbb{P}_\theta(a \mid s)\right] - \lambda\,\operatorname{KL}\bigl(\mathbb{P}_{\theta_i}(\cdot \mid s) \,\Vert\, \mathbb{P}_\theta(\cdot \mid s)\bigr)\right],$$

where $Q_{\theta_i}$ is the unregularized action value of the current policy, estimated from off-policy data by the Retrace operator (Equation 13), $\mu_q$ is the stationary distribution given by samples from the replay buffer, and $\lambda$ is the strength of the Gaussian prior that regularizes the M-step, whose covariance is the empirical Fisher information matrix of the current policy divided by $\lambda$ (Equation 10). In the E-step the soft KL regularization of Equation (6) is replaced by a hard constraint,

$$\max_q\; \mathbb{E}_{\mu(s)}\left[\mathbb{E}_{q(a \mid s)}\left[Q_{\theta_i}(s,a)\right]\right] \quad \text{such that} \quad \mathbb{E}_{\mu(s)}\left[\operatorname{KL}\bigl(q(\cdot \mid s) \,\Vert\, \mathbb{P}_{\theta_i}(\cdot \mid s)\bigr)\right] < \varepsilon,$$

whose solution is the proportion above, with the temperature $\eta^\star$ found by minimizing a convex dual (Equations 7–9); with a parametric variational distribution the same step is optimized by likelihood-ratio or action-value gradients, as in TRPO or PPO but with the KL reversed (Section 3.2). The M-step is then the weighted maximum a-posteriori estimation of Equation (10), which the Gaussian prior turns into the KL-penalized update above and into the hard-constrained version that bounds the forward KL divergence of the new policy from the current one (Equations 11–12). The E-step thus uses the reverse, mode-seeking KL divergence and the M-step the forward, moment-matching one, which reduces the tendency of the entropy of the parametric policy to collapse (Section 3.3).

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$ of a trajectory.
> - $\gamma$ — the discount factor of the return.
> - $\tau$ — a trajectory of the environment, a sequence of states and actions.
> - $\mathrm{O}$ — the event of obtaining maximum reward, the outcome the likelihood of optimality is about; the source writes it `O`.
> - $\alpha$ — the temperature of the likelihood $\mathbb{P}(\mathrm{O} \mid \tau) \propto \exp(\sum_t r_t / \alpha)$.
> - $\mathcal{J}$ — the KL-regularized lower bound on the likelihood of optimality that the algorithm improves by coordinate ascent.
> - $q$ — the auxiliary variational distribution over actions, written `q` in the source; $q_i(a \mid s)$ is its choice at iteration $i$.
> - $Q$ — the unregularized action value of the current policy, $Q_{\theta_i}(s,a)$, the expected discounted return from state $s$ and action $a$ under that policy.
> - $\mu_q$ — the stationary distribution over states given by samples from the replay buffer, over which the E-step and the M-step average.
> - $\varepsilon$ — the bound of the hard KL constraints of the E-step and the M-step, written `ϵ` in the source.
> - $\eta^\star$ — the temperature of the exponentiated action value in the E-step solution, found by minimizing the convex dual of the constrained problem; the source writes it `η*`.

```quote
The algorithm alternates between two phases which we refer to as E and M step in reference to an EM-algorithm. The E-step improves $\mathcal{J}$ with respect to $q$. [...] The M-step then updates the parametric policy in a supervised learning step using the reweighted state-action samples from the E-step as targets. [...] robust updates via hard trust-region constraints in both the E and the M step.
```

## Remarks

- The source writes the policy as `π`, its parameters as `θ` and `θ_i`, the variational distribution as `q`, the action value as `Q`, the trajectory distribution as `p_π(τ)`, the event of optimality as `O`, the temperature of the likelihood as `α`, the hard-constraint bound as `ϵ`, the exponentiated-action-value temperature as `η*` and the prior strength as `λ`; this note writes the probability of an action under the policy as $\mathbb{P}_\theta(a \mid s)$, because $\pi$ is the wiki's circle constant, and keeps $\theta$, $q$, $Q$, $\alpha$, $\varepsilon$, $\eta^\star$ and $\lambda$ as the source writes them, with $\varepsilon$ for `ϵ`, $\eta^\star$ for `η*` and the upright $\mathrm{O}$ for the event `O`, which the wiki's `$O$` is reserved for orders of growth.
- The `trust-region` property is `constraint` because both steps keep the update close to the previous policy by a hard KL constraint rather than by a penalty: the E-step replaces its soft regularization with the hard constraint of Equation (7), and the M-step's Gaussian prior of Equation (10) is equivalently the KL penalty of Equation (11) or the hard constraint of Equation (12); the source calls both "hard trust-region constraints" (Section 3). The paper notes that the E-step uses the reverse, mode-seeking KL divergence and the M-step the forward, moment-matching one (Section 3.3).
- The `baseline` property is left empty: the source states a value-function baseline $\mathbb{E}_\pi[Q(s,\cdot)]$ for the parametric E-step of its ablation study (Section 5.1.1, footnote 3) and states no baseline for the algorithm it defines, whose non-parametric E-step re-weights the state-action samples by $\exp(Q_{\theta_i}(s,a)/\eta^\star)$ and whose Q-regression of Equation (13) subtracts none. That the algorithm it defines subtracts none is read off the equations, not stated.
- The `approach` property is `actor-critic` because the algorithm learns both a policy, through the supervised M-step, and an action-value function, through the Retrace regression of Section 4. The `world-model` property is `no`: the paper states that it does not assume the availability of a transition model (Section 2). The `on-policy` property is `no`: the Q-function is estimated from off-policy data in an experience replay buffer, and the paper calls the implementation fully off-policy (Section 4, Section 5.1.1).
- The `action-space` property lists both spaces the paper covers: a Gaussian policy for the continuous control experiments (Section 5, Appendix D) and a categorical policy for the discrete Atari experiment, which the authors present as a proof of concept (Section 5.3, Appendix B).
- The entry is not a `variant-of` any entry of the catalogue: MPO is a new algorithm that the paper derives from an inference view of reinforcement learning, and the sources it relates to, TRPO, PPO, REPS and the EM policy search methods, are not changes it makes to them. Its `built-from` is [[Retrace]], whose policy evaluation operator it uses for the action-value function of Section 4, as no property of its family names.
- The monotonic-improvement guarantee of Appendix A is for the variant of the algorithm whose prior on the parameters is uninformative; the practical algorithm keeps a Gaussian prior around the current policy (Section 3.3), and the paper states no guarantee for that variant. The paper's experiments use one set of hyperparameters across the tasks: $\varepsilon = 0.1$, $\varepsilon_\mu = 0.1$, $\varepsilon_\Sigma = 0.0001$, discount factor $0.99$ and Adam learning rate $0.0005$ (Appendix C).
- No figure of this wiki plots a maximum a posteriori policy optimization update or its learning curves, and the paper's figures are learning curves of the algorithm rather than figures of its update rule, so the page shows no figure.