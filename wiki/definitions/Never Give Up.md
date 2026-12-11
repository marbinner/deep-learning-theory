---
type: definition
kind: procedure
family: rl-algorithm
aliases: [NGU]
summary: "An off-policy, value-based agent that learns a family of policies with one action-value network on an intrinsic reward that multiplies an episodic k-nearest-neighbour novelty by a life-long novelty from random network distillation."
axis: algorithm
source: "[[badia2020never]]"
locator: "Abstract; Sections 2 and 3; Section 4.2; Appendices A and F"
built-from: ["[[R2D2]]", "[[Retrace]]", "[[Prioritized experience replay]]", "[[Random network distillation]]"]
approach: value-based
on-policy: false
value-function: true
action-space: [discrete]
review: draft
---

**Never Give Up** (NGU) is an off-policy, value-based reinforcement-learning agent that learns a family of $N$ policies with one action-value network, each policy $q$ maximising the return of the augmented reward $r_{q,t}$, which adds the intrinsic reward of an exploration bonus to the extrinsic reward of the game. The bonus does not vanish as the environment becomes familiar: it multiplies an episodic novelty, which is large for a state that the current episode has not visited, by a life-long curiosity factor, which falls as a state becomes familiar across episodes,

$$r^{\text{i}}_t = r^{\text{episodic}}_t \cdot \min\bigl\{\max\{\kappa_t, 1\}, C\bigr\}.$$

The episodic novelty is the inverse square root of a pseudo-count $\nu(z_t)$ of the current controllable state $\chi(z_t)$, estimated from the $k$ nearest neighbours of $\chi(z_t)$ in an episodic memory that holds the controllable states of the observations of the current episode, with the inverse kernel $K$,

$$r^{\text{episodic}}_t = \frac{1}{\sqrt{\nu(z_t)}} \approx \frac{1}{\sqrt{\sum_{j=1}^{k} K\bigl(\chi(z_t), \chi_j\bigr)} + \zeta}, \qquad K\bigl(\chi(z_t), \chi_j\bigr) = \frac{\varepsilon}{\lVert \chi(z_t) - \chi_j \rVert^2 / \Delta + \varepsilon},$$

where $\chi$ is an embedding network trained to predict, from two consecutive observations, the action taken between them, so that the controllable state holds what the agent can control, and $\chi_j$ is the stored controllable state of the $j$-th nearest observation. The life-long factor $\kappa_t$ is one plus the error of a predictor network $\hat\psi$ on the observation, standardised by a running mean and standard deviation of that error, which is the intrinsic reward of [[Random network distillation]] applied to a fixed random network $\psi$. The agent is built on [[R2D2]]: many actors act with a small probability of a random action and feed a prioritized replay buffer, a learner trains the network on sequences sampled from it with a transformed [[Retrace]] loss, and the family of policies is learned as one universal value function that concatenates the one-hot encoding of the policy, the previous action and the previous intrinsic and extrinsic rewards to the output of the network, so that the exploitative policy, whose weight of the intrinsic reward is zero, shares weights with the exploratory ones and is learned from them. The weights of the intrinsic reward rise from $0$ for the exploitative policy to $0.3$ for the most exploratory one, and the discount factors fall from $0.997$ to $0.99$ over the same range.

> [!notation]
> - $r$ — a reward; $r_{q,t} = r^{\text{e}}_{t} + \beta_{q}\, r^{\text{i}}_{t}$ is the total reward of policy $q$ at time $t$, $r^{\text{e}}_{t}$ the extrinsic reward of the game, and $r^{\text{i}}_{t}$ an intrinsic reward, a novelty bonus, the product of a per-episode novelty and a life-long novelty clipped above at $5$, the source's chosen maximum reward scaling; the source computes the life-long novelty with [[Random network distillation]].
> - $\beta$ — the exploration rate of policy $q$: the factor by which the intrinsic reward enters the total reward of that policy.
> - $N$ — the number of policies in the family; $32$ in the source's experiments.
> - $q$ — an index over the $N$ policies of the family; the source writes `i` for the index of a policy.
> - $z_t$ — the observation at time $t$: what the environment gives the actor, and what the network and the embedding network read. The source writes it `x`.
> - $\chi$ — the embedding network that maps an observation to its controllable state; $\chi(z_t)$ is the controllable state of the observation $z_t$, and $\chi_j$ that of the $j$-th stored observation. The source writes it `f`.
> - $\nu$ — the pseudo-count of a controllable state: how often a state like it has been visited in the current episode.
> - $\zeta$ — the pseudo-counts constant, which keeps the count above zero: $0.001$ in the source's experiments.
> - $\varepsilon$ — the constant of the inverse kernel. The source writes it `ε`.
> - $\Delta$ — the running average of the squared distance from a controllable state to its $k$-th nearest stored state. The source writes it `d^2_m`.
> - $\kappa_t$ — the life-long curiosity factor at time $t$: one plus the standardised error of the random network distillation predictor.
> - $C$ — the maximum reward scaling that clips the life-long factor: $5$ in the source's experiments. The source writes it `L`.
> - $\psi$ — the fixed random network of random network distillation.
> - $\hat\psi$ — the predictor network of random network distillation, trained to predict the output of $\psi$; its error gives $\kappa_t$.

```quote
This paper makes the following contributions: (i) defining an exploration bonus combining life-long and episodic novelty to learn exploratory strategies that can maintain exploration throughout the agent's training process (to never give up), (ii) to learn a family of policies that separate exploration and exploitation using a conditional architecture with shared weights, (iii) experimental evidence that the proposed method is scalable and performs on par or better than state-of-the-art methods on hard exploration tasks. [...] The reward is composed of two blocks: an episodic novelty module and an (optional) life-long novelty module [...] A life-long (or inter-episodic) novelty module provides a long-term novelty signal to statefully control the amount of exploration across episodes. We do so by multiplicatively modulating the exploration bonus $r_{t}^{\text{episodic}}$ with a life-long curiosity factor, $\alpha_{t}$. [...] Specifically, we combine $\alpha_{t}$ with $r_{t}^{\text{episodic}}$ as follows (see also Fig. 1 (right)): [...] where $L$ is a chosen maximum reward scaling (we fix $L=5$ for all our experiments). Mixing rewards this way, we leverage the long-term novelty detection that $\alpha_{t}$ offers, while $r_{t}^{i}$ continues to encourage our agent to explore all the controllable states.
```

## Remarks

- `world-model`, `trust-region` and `baseline` are left empty: the source states none of them in words. The two networks the agent trains besides the value network, the embedding network $\chi$ of the inverse dynamics model and the predictor $\hat\psi$ of the random network distillation, are no model of the environment's transitions; the agent's step is not held close to a previous policy; and the paper subtracts no baseline from a return.
- `on-policy` is false and `value-function` is true: the actors act with a small probability of a random action while the learner trains on sequences sampled from the prioritized replay buffer, and the quantity the agent learns is an action value, with a transformed Retrace loss.
- The source writes the observation as `x`, the embedding as `f`, the episodic memory as `M`, the running average of squared distances as `d^2_m`, the clipping factor as `L` and the life-long factor as `α_t`. This note writes the observation $z_t$ and the embedding $\chi$, and names the memory in words, because $x$ is the wiki's input, $f$ the model's output and $\varphi$ the activation; the running average, the clipping factor and the life-long factor are written $\Delta$, $C$ and $\kappa_t$.
- The constant $\varepsilon$ of the inverse kernel is given no value here: Section 2 fixes it to $10^{-3}$ and Table 6 of Appendix F lists $0.0001$ for the same constant, and the two disagree. The source's `ξ` is another constant, the cluster distance of Algorithm 1, which is $0.008$ in Table 6 and which this note does not use, its kernel following Eq. (3).
- The name is the paper's: the exploration bonus is defined to keep the agent exploring throughout training, "to never give up".
- The source evaluates the agent on the six hard exploration games and on the 57 games of the [[Arcade Learning Environment]]; the entry states what the agent is, and the paper note reports what it reaches.
