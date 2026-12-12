---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Advantage weighted actor critic]
summary: "An off-policy actor-critic algorithm that learns from a prior offline dataset and keeps improving with online interaction, the critic by bootstrapping and the policy by maximum likelihood weighted by the exponentiated advantage."
axis: algorithm
source: "[[nair2020awac]]"
locator: "Section IV, Algorithm 1"
approach: actor-critic
on-policy: no
value-function: yes
world-model: no
trust-region: constraint
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Advantage weighted actor critic** (AWAC) is an off-policy actor-critic algorithm that learns from a prior offline dataset and then keeps improving with online interaction: an actor and a critic are trained together, the critic by bootstrapping and the actor by maximum likelihood on a replay buffer, each transition of the buffer weighted by the exponentiated advantage its action earned. With $g_\theta(a \mid s)$ the density of the action $a$ in the state $s$ under the policy with parameters $\theta$, $Q_\omega(s,a)$ the action-value function of the current policy with parameters $\omega$, $A(s,a)$ its advantage, $\mathcal{M}$ the replay buffer of transitions seen so far, $\kappa > 0$ a constant and $Z(s)$ the normalizing constant of the optimal policy at a state, one iteration of the algorithm first refits the critic by minimizing the Bellman error on a transition of the buffer, in which $s'$ is the state the action taken in $s$ leads to and $a'$ an action the policy takes in it,

$$\omega \leftarrow \arg\min_{\omega} \mathbb{E}_{(s,a,r,s') \sim \mathcal{M}} \left[ \left( Q_\omega(s,a) - \bigl( r + \gamma\, \mathbb{E}_{a'} \left[ Q_\omega(s',a') \right] \bigr)^2 \right) \right],$$

and then fits the policy to the actions of the buffer, weighting each pair by the advantage the critic of the previous iteration gives it,

$$\theta_{k+1} = \arg\max_{\theta} \mathbb{E}_{(s,a) \sim \mathcal{M}} \left[ \log g_\theta(a \mid s)\, \exp\!\left( \tfrac{1}{\kappa} A(s,a) \right) \right],$$

the second step with the critic of the first held fixed. The second step is the projection onto the parametric policies of the solution of a constrained policy search: the policy that maximizes the expected advantage $A(s,a)$ subject to a bound $\varepsilon$ on its Kullback–Leibler divergence to the distribution the buffer was drawn from. The update is a weighted maximum likelihood: the constraint of the derivation is what keeps the policy close to the data, and because no behaviour model is fitted the paper says AWAC is far less conservative than the methods that fit one and incorporates new data during online fine-tuning better than they do. The derivation and the implementation leave the per-state constant $Z(s)$ out of the weights and treat $\kappa$ as a fixed hyperparameter.

> [!notation]
> - $s$, $a$, $r$ — a state of the environment, an action taken in it, and the reward that action receives.
> - $\gamma$ — the discount factor of the return.
> - $Q_\omega(s,a)$ — the action value of an action in a state under the current policy: the expected return of taking it and then acting by the policy, with parameters $\omega$.
> - $\omega$ — the parameters of the action-value network, the critic.
> - $A(s,a)$ — the advantage of an action in a state: its action value less the value of the state.
> - $g_\theta(a \mid s)$ — the policy: the density of an action in a state, with parameters $\theta$.
> - $\mathcal{M}$ — the replay buffer: the transitions that were collected and are sampled again.
> - $\kappa$ — the constant of the Kullback–Leibler bound of the constrained policy search the update comes from, fixed to a hyperparameter in the implementation.
> - $\varepsilon$ — the bound on the divergence of the new policy to the distribution the buffer was drawn from.
> - $Z(s)$ — the normalizing constant of the closed-form policy at a state: the integral of the weight the behaviour density times the exponentiated advantage puts on an action, which the implementation leaves out.
> - $V(s)$ — the value of a state under the policy being improved: the expected return from it under that policy, so that $A(s,a)=Q(s,a)-V(s)$.

```quote
We can therefore write this optimization as: [...] and the closed form solution to this problem is [...] When using function approximators, such as deep neural networks as we do, we need to project the non-parametric solution into our policy space. [...] This actor update amounts to weighted maximum likelihood (i.e., supervised learning), where the targets are obtained by re-weighting the state-action pairs observed in the current dataset by the predicted advantages from the learned critic, without explicitly learning any parametric behavior model, simply sampling $(s,a)$ from the replay buffer $\beta$.
```

## Remarks

- The source writes the policy as `π_θ(a|s)`, the action-value as `Q^π` with parameters `φ`, the replay buffer as `β` and the dataset as `𝒟`; this note writes the policy as $g_\theta(a \mid s)$ and its parameters as $\theta$, since the wiki's registry gives $\theta$ to all trainable parameters, the action-value parameters as $\omega$, the replay buffer as $\mathcal{M}$, which [[Soft actor-critic]] writes the same way, and the dataset as $\mathcal{D}$, the wiki's distribution of the data, since a transition of the dataset is a draw from it. The Lagrange multiplier of the source, written `λ`, is $\kappa$ here, because $\lambda$ is the wiki's penalty strength, and the constant it writes `α` for the minimum probability of the policy is not used in the update.
- The property `trust-region: constraint` records the constraint of the derivation, Equation 9: the policy maximizes the expected advantage subject to a bound $\varepsilon$ on its Kullback–Leibler divergence to the distribution the buffer was drawn from. The implemented update does not enforce it: the paper drops the per-state normalizing constant $Z(s)$ of the optimal policy from the weights (Appendix A-B), treats $\kappa$ as a hyperparameter rather than updating it by dual gradient descent, and samples the pairs from the buffer rather than from the distribution the derivation asks for.
- The property `baseline: critic` records that the weights are the advantage of the learned action-value function of the current policy, not a Monte-Carlo return; the paper sets this against advantage-weighted regression, which estimates the value of the behaviour policy by Monte-Carlo returns or by the trace of TD errors (Section V), and against ABM-MPO, which needs a model of the behaviour policy (Section IV).
- The property `action-space` follows the setting the algorithm is stated for, an arbitrary policy class and a replay buffer of transitions; the environments it is run in have continuous actions and its implementation builds on twin soft actor-critic, but the source nowhere restricts the update to one of the two.
- The critic of the implementation is the twin action-value critic of twin soft actor-critic, which takes its twin Q-function architecture from TD3, and the paper clamps the action value at most zero in the dextrous manipulation experiments, whose rewards are non-positive, finding that this stabilizes training (Appendix A-B). The source restricts the update nowhere and states no experiment outside continuous action spaces: every environment it runs has continuous actions, from the 24 to 30 dimensional ones of the simulation tasks to the 9 of the real valve and the 19 of the real hand.
- The property `variant-of` is left out: the paper relates the update to [[Advantage-weighted regression]] but names no entry of this catalogue that AWAC changes.
- No figure of this wiki plots an advantage-weighted policy update or the learning curves of this algorithm, and the figures of the paper that show them are not figures of this wiki, so the page shows no figure.
