---
type: definition
kind: procedure
family: rl-algorithm
aliases: [AWR]
summary: "An off-policy reinforcement learning algorithm that learns a value function and a policy by two supervised regressions on a replay buffer of past policies, weighting each state-action pair by the exponentiated advantage."
axis: algorithm
source: "[[peng2019advantage]]"
locator: "Section 3, Algorithm 1"
approach:
on-policy: no
value-function: yes
world-model: no
trust-region: constraint
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Advantage-weighted regression** (AWR) is an off-policy reinforcement learning algorithm that performs policy improvement by two supervised regressions on a replay buffer: it fits a value function to the returns of the buffer and then fits the policy to the actions of the buffer, weighting each state-action pair by the exponentiated advantage, so that actions that earned more than the fitted value of their state receive more of the policy's likelihood. With $\mathcal{D}$ the replay buffer of transitions $(s, a, r)$ collected under the policies of past iterations, $\mathbb{P}_\theta(a \mid s)$ the probability that the policy with parameters $\theta$ takes action $a$ in state $s$, $V(s)$ the fitted value of a state, $\hat R(s,a)$ the fitted return of the pair, $\gamma$ the discount factor, $\beta > 0$ a fixed temperature and $\omega_{\max}$ a weight-clipping threshold, one iteration of the algorithm fits the value function and then the policy

$$V \leftarrow \arg\min_{V} \mathbb{E}_{(s,a) \sim \mathcal{D}} \left[ \left( \hat R(s,a) - V(s) \right)^2 \right],$$

$$\theta_{k+1} = \arg\max_{\theta} \mathbb{E}_{(s,a) \sim \mathcal{D}} \left[ \log \mathbb{P}_\theta(a \mid s)\, \exp\!\left( \frac{1}{\beta} \bigl( \hat R(s,a) - V(s) \bigr) \right) \right],$$

the second step with the value function of the first held fixed. The implementation clips the weights at $\omega_{\max}$ to keep the gradients bounded (Section 3.3). The return $\hat R(s,a)$ of a pair in the buffer is approximated by TD($\kappa$) returns that bootstrap from the value function of the previous iteration, the states are sampled uniformly from the buffer rather than from the discounted state distribution the derivation asks for, and in the fully off-policy setting, where the buffer is a fixed dataset of demonstrations, the same update can be read as an advantage-weighted form of behavior cloning: the weight of each pair grows exponentially in its advantage, clipped at $\omega_{\max}$, so that demonstration actions that receive higher advantages receive higher likelihoods.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r$ — the reward received for an action in a state.
> - $\gamma$ — the discount factor of the return.
> - $V$ — the fitted value of a state: the expected return from it under the policy that collected the data.
> - $A(s,a)$ — the advantage of an action in a state: its return less the value of the state, $A(s,a) = \hat{R}(s,a) - V(s)$.
> - $\beta$ — the Lagrange multiplier of the constrained policy search the update comes from, fixed to a constant in implementation.
> - $\omega_{\max}$ — the threshold to which the weights are clipped, so that a pair with a large advantage cannot explode the gradients.
> - $\kappa$ — the trace parameter of the TD($\kappa$) returns, written $\lambda$ in the source.

```quote
Finally, the same buffer is used to fit a new policy using advantage-weighted regression, where each state-action pair in the buffer is weighted according to the exponentiated advantage $\exp(\frac{1}{\beta}A^{\mathcal{D}}({\mathbf{s}},{\mathbf{a}}))$, with the advantage given by $A^{\mathcal{D}}({\mathbf{s}},{\mathbf{a}})=\mathcal{R}_{{\mathbf{s}},{\mathbf{a}}}^{\mathcal{D}}-V^{\mathcal{D}}({\mathbf{s}})$ and $\beta$ is a hyperparameter. AWR uses only supervised regression as learning subroutines, making the algorithm very simple to implement.
```

## Remarks

- The source writes the policy as `π`, the replay buffer as `𝒟`, the value function as `V_k^𝒟`, the return as `ℛ_{s,a}^𝒟` and the temperature as `β`; this note writes the probability of an action under the policy as $\mathbb{P}_\theta(a \mid s)$, because $\pi$ is the wiki's circle constant, and names the buffer $\mathcal{D}$ as it does. The source writes the return as `ℛ` with a script R and the fitted value as `V` with a superscript script D; this note writes them $\hat R(s,a)$ and $V(s)$, and gives the advantage $A(s,a) = \hat R(s,a) - V(s)$ a name of its own, since the source's `A^𝒟` is exactly that difference. The trace parameter of TD($\lambda$) the source writes `λ` is written $\kappa$ here, because $\lambda$ is the wiki's penalty strength.
- The update comes from a constrained policy search problem (Section 3.1): the policy maximizes the expected improvement of a policy over the policy that collected the data — the expected return of one less the expected return of the other — subject to a Kullback–Leibler divergence constraint to the sampling policy, the Lagrangian of that problem gives an optimal policy proportional to the sampling policy times the exponentiated advantage, and projecting it onto the parameterized policies by weighted maximum likelihood is the update of Algorithm 1; the paper derives AWR as an approximate solution of that constrained problem (Section 3.1). The property `trust-region: constraint` records that constraint of the derivation (Equation 6, and Equation 14 in the replay extension). The implemented update does not enforce it: Section 3.3 fixes the Lagrange multiplier $\beta$ to a constant in place of updating it adaptively and clips the weights at $\omega_{\max}$; Appendix A, in a derivation of its own, relaxes the hard constraint to a soft one with coefficient $\beta$, and Section 5 calls the $\beta$ term of the Lagrangian a trust region penalty.
- The replay buffer is what makes the algorithm off-policy: the sampling policy is a mixture of the past policies $\{\pi_1, \dots, \pi_k\}$ that the buffer holds, and the derivation of Section 3.2 shows that the update optimizes the expected improvement over that mixture, with a single value function fitted to the weighted average of the per-policy values in place of separate value functions for each policy.
- The implementation (Section 3.3 and Appendix C) samples states uniformly from the buffer rather than from the discounted state distribution the derivation asks for, approximates the return with TD($\kappa$) returns that bootstrap from the value function of the previous iteration, fixes the Lagrange multiplier at $\beta = 0.05$ in all experiments rather than updating it adaptively, clips the weights at $\omega_{\max} = 20$, and uses a policy network of two hidden layers of 128 and 64 ReLU units and a separate value network of a similar architecture with a single linear output unit; the replay buffer holds 50k of the most recent samples and each iteration collects about 2000 of them.
- The property `approach` is left empty: the source names no approach of its own for the algorithm, describing it as a regression-based policy search and a supervised learning method, and none of the five the catalogue offers fits it exactly.
- No figure of this wiki plots an advantage-weighted regression update or its learning curves, and the figure of the paper that shows them is not one of them, so the page shows no figure.