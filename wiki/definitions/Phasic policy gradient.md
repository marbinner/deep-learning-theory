---
type: definition
kind: procedure
family: rl-algorithm
aliases: [PPG]
summary: "An on-policy actor-critic method that alternates a policy phase of PPO updates with an auxiliary phase that distils value-function features into the policy, so that the value function can be optimized with a higher level of sample reuse."
axis: algorithm
source: "[[cobbe2021phasic]]"
locator: "Section 2, Algorithm 1"
approach: actor-critic
on-policy: true
value-function: true
world-model: false
trust-region: clipping
baseline: critic
variant-of: "[[Proximal policy optimization]]"
built-from: "[[Generalized advantage estimation]]"
review: draft
---

**Phasic policy gradient** (PPG) is an on-policy actor-critic method that alternates two phases: a policy phase, in which the policy is trained with the clipped surrogate objective of [[Proximal policy optimization]] while a separate value network is fitted to value targets, and an auxiliary phase, in which the same policy network is trained on the data collected in the policy phase with a joint objective that combines an auxiliary loss with a behavioural-cloning loss that keeps the policy close to the one it had when the phase began. The auxiliary loss is the squared error of an auxiliary value head of the policy network against the value targets, so that the value function teaches features to the policy without the policy and value objectives interfering during the policy phase.

The policy phase optimizes the clipped surrogate objective

$$\mathcal{L}^{\mathrm{clip}} = \hat{\mathbb{E}}_t\left[\min\left(\varrho_t(\theta)\hat A_t,\ \operatorname{clip}\left(\varrho_t(\theta),\, 1-\varepsilon,\, 1+\varepsilon\right)\hat A_t\right)\right]$$

plus an entropy bonus for the policy, with respect to the policy parameters, and fits the value network to its squared error; the auxiliary phase optimizes

$$\mathcal{L}^{\mathrm{joint}} = \mathcal{L}^{\mathrm{aux}} + \beta_{\mathrm{clone}}\,\hat{\mathbb{E}}_t\left[\operatorname{KL}\left[\mathbb{P}_{\theta_{\mathrm{old}}}(\cdot \mid s_t),\, \mathbb{P}_\theta(\cdot \mid s_t)\right]\right], \qquad \mathcal{L}^{\mathrm{aux}} = \frac{1}{2}\,\hat{\mathbb{E}}_t\left[\left(U(s_t) - \hat V^{\mathrm{targ}}_t\right)^2\right],$$

where $U$ is the auxiliary value head, which shares all parameters with the policy except the final linear layers, and $\hat V^{\mathrm{targ}}_t$ are the value targets computed with [[Generalized advantage estimation]] during the policy phase and held fixed through the auxiliary phase. The paper's default runs the policy phase for $32$ updates, with one policy epoch and one value epoch per rollout, and then the auxiliary phase for six epochs over all the data collected, with a cloning weight of one.

> [!notation]
> - $\beta_{\mathrm{clone}}$ — the weight of the behavioural-cloning loss in the objective of the auxiliary phase.
> - $U$ — the auxiliary value head of the policy network, which shares the policy's parameters except the final linear layers and is trained only to shape the policy's features.
> - $\hat V^{\mathrm{targ}}_t$ — the value target of the state at step $t$, computed during the policy phase and held fixed through the auxiliary phase.

```quote
In PPG, training proceeds in two alternating phases: the policy phase, followed by the auxiliary phase. During the policy phase, we train the agent with Proximal Policy Optimization (PPO) (Schulman et al., 2017). During the auxiliary phase, we distill features from the value function into the policy network, to improve training in future policy phases. Compared to PPO, the novel contribution of PPG is the inclusion of periodic auxiliary phases.
```

## Remarks

- The source writes the policy as `π_θ`, the probability ratio as `r_t(θ)`, the objectives as `L^clip`, `L^value`, `L^joint` and `L^aux`, the cloning weight as `β_clone`, the auxiliary value head as `V_{θ_π}`, the value targets as `V̂^targ`, and the hyperparameters as `N_π`, `E_π`, `E_V` and `E_aux`. This note writes the probability as $\mathbb{P}_\theta(a \mid s)$ and the ratio as $\varrho_t(\theta)$, as [[Proximal policy optimization]] does, the objectives as $\mathcal{L}$ with superscripts, and the auxiliary value head as $U$ because $\pi$ is the wiki's circle constant.
- The source's default uses disjoint policy and value networks, and it reports a single-network variant that detaches the value-function gradient at the last layer shared with the policy during the policy phase and takes the full gradient during the auxiliary phase; this variant performs almost as well as the default while recovering the roughly doubled parameter count of the default relative to the PPO baseline (Section 3.6).
- The source compares clipping with a fixed KL penalty of weight one, which performs remarkably similarly under reward normalization (Section 3.5), and it says that PPG is in principle compatible with the policy objectives of any actor-critic algorithm (Section 4).
- The auxiliary phase also performs additional training of the value network on the same data; the ablation of Appendix C finds that this is convenient but not essential, since extra value-function training can instead be moved into the policy phase (Section 2, Appendix C).
- The source's experiments are on [[Procgen Benchmark]], where it reports significantly better sample efficiency than a tuned PPO baseline in nearly every environment (Section 3.1). It does not state the action space for which PPG is defined, so this entry leaves `action-space` empty.
