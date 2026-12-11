---
type: definition
kind: procedure
family: rl-algorithm
summary: "An off-policy, value-based agent that trains one recurrent action-value network over a family of Atari policies and uses a per-actor bandit to choose each episode's policy; it first passes the human benchmark on all 57 games."
axis: algorithm
source: "[[badia2020agent57]]"
locator: "Abstract; Sections 1, 2, 3.1, 3.2, 4 and 5; Appendices A, E, F and G"
variant-of: "[[Never Give Up]]"
built-from: ["[[R2D2]]", "[[Retrace]]", "[[Prioritized experience replay]]", "[[Random network distillation]]"]
approach: value-based
on-policy: false
value-function: true
action-space: [discrete]
review: draft
---

**Agent57** is a value-based, off-policy variant of [[Never Give Up]] that learns a family of policies of one Atari game with a single recurrent action-value network. The game is an MDP whose observation is the current observation $s$ that the environment gives the actor and whose actions are those of the action space, whose cardinal number is $18$ in the case of the Atari games; the total reward of a step is $r_{q,t} = r^{\text{e}}_{t} + \beta_{q}\, r^{\text{i}}_{t}$, where $r^{\text{e}}_{t}$ is the extrinsic reward of the game, $r^{\text{i}}_{t}$ is an intrinsic reward built from episodic and lifelong novelty, and the exploration rate $\beta_{q} \in \mathbb{R}^{+}$ scales it. A family of $N$ policies is indexed by a one-hot vector $q$: the pair $(\beta_{q}, \gamma_{q})$ gives the scale of the intrinsic reward and the discount factor of policy $q$, so that the agent learns the $N$ optimal action values $Q^\star_{r_{q}}$ of the $N$ implied MDPs. The network is

$$Q(s,a,q;\theta) = Q(s,a,q;\theta^{\text{e}}) + \beta_{q}\, Q(s,a,q;\theta^{\text{i}}),$$

a sum of an extrinsic and an intrinsic part: $\theta^{\text{e}}$ and $\theta^{\text{i}}$ are the parameters of two recurrent networks of identical architecture, trained separately on the same sampled sequences of transitions with two transformed [[Retrace]] losses, one on the rewards $r^{\text{e}}_{t}$ and one on the rewards $r^{\text{i}}_{t}$, but both with the same greedy target policy $g(s) = \arg\max_{a} Q(s,a,q;\theta)$. The split lets each network adapt to the scale and the variance of its own reward and keeps the state of the optimizer apart for the two parts.

Data collection and learning are decoupled as in [[R2D2]]: many actors interact with independent copies of the game, each following an $\varepsilon_{l}$-greedy policy with respect to its own copy of the network, and send sequences of transitions to a central [[Prioritized experience replay]] buffer; a learner samples from the buffer, updates the network, and sends its weights back. Instead of choosing the pair $(\beta_{q}, \gamma_{q})$ uniformly as [[Never Give Up]] does, each actor runs a meta-controller, a non-stationary multi-armed bandit with one arm per policy: at the start of each episode it picks the arm $G_{k}$, the actor then acts $\varepsilon_{l}$-greedily with respect to $Q(s,a,G_{k};\theta_{l})$ for the whole episode, and the undiscounted extrinsic episode return $Y^{\text{e}}_{k}(G_{k})$ is the bandit's reward signal. The bandit is a simplified sliding-window upper-confidence-bound method with $\varepsilon_{\texttt{UCB}}$-greedy exploration, run independently on each actor because each follows a different $\varepsilon_{l}$-greedy policy. With $N = 32$ policies, discounts from $0.99$ to $0.9999$, and six seeds, the source reports that Agent57 outperforms the human benchmark on all $57$ games of the [[Arcade Learning Environment]], with a capped mean human normalized score of $100.00$, a mean of $4766.25$ and a median of $1933.49$.

> [!notation]
> - $s$ — a state of the environment: the current observation that the environment gives the actor and that the network reads.
> - $a$ — an action taken in a state; the source writes `\mathcal{A}` for the set of actions, of cardinality $18$ on Atari.
> - $q$ — an index over the $N$ policies of the family: the source writes `j` for a one-hot vector that indexes one of the $N$ implied MDPs, and `J_k` for the arm the bandit of the $k$-th episode picks, written here $G_{k}$.
> - $N$ — the number of policies in the family; $32$ in the source's experiments.
> - $\beta_{q}$ — the exploration rate of policy $q$: the factor by which the intrinsic reward enters the total reward of that policy.
> - $\gamma_{q}$ — the discount factor of policy $q$.
> - $r$ — a reward; $r_{q,t} = r^{\text{e}}_{t} + \beta_{q}\, r^{\text{i}}_{t}$ is the total reward of policy $q$ at time $t$, $r^{\text{e}}_{t}$ the extrinsic reward of the game, and $r^{\text{i}}_{t}$ an intrinsic reward, a novelty bonus, the product of a per-episode novelty and a life-long novelty clipped above at $5$, the source's chosen maximum reward scaling; the source computes the life-long novelty with [[Random network distillation]].
> - $G$ — an arm of the bandit: $G_{k}$ is the arm the bandit of the $k$-th episode picks, standing for the policy $(\beta_{q}, \gamma_{q})$ that the actor follows for that whole episode.
> - $Q$ — the action value: the discounted total reward of taking an action in a state and following a policy after it; $Q^\star_{r_{q}}$ is the optimal one for the reward of policy $q$.
> - $g$ — a policy: a rule that chooses an action at each state; $g$ is the greedy policy $\arg\max_{a} Q(s,a,q;\theta)$ used as the target of both losses. The source writes it `π`.
> - $Y$ — an episode return: $Y^{\text{e}}_{k}(G_{k})$ is the undiscounted extrinsic return of the $k$-th episode under the arm $G_{k}$, the reward signal of the bandit.
> - $\varepsilon_{l}$ — the probability that actor $l$ plays a uniformly random action instead of the greedy one: $\varepsilon_{l} = \varepsilon^{1+\alpha l/(L-1)}$, where the bare $\varepsilon$ is the rate of the first actor, $0.4$ in the source's experiments, and $\alpha = 8$ and $L = 256$ actors are the source's other two constants; the rate shrinks with the actor index $l$, from $0.4$ at $l = 0$ down to $\varepsilon^{1+\alpha} \approx 2.6\times10^{-4}$ at the last actor, so the first actor explores the most and the last the least.
> - $\alpha$ — the exponent's coefficient in $\varepsilon_{l} = \varepsilon^{1+\alpha l/(L-1)}$, which makes the rate fall with the actor index: $8$ in the source's experiments. It is not the life-long novelty, which the source writes as a time-indexed symbol of its own.
> - $\varepsilon_{\texttt{UCB}}$ — the probability that the bandit of a meta-controller plays a random arm instead of the upper-confidence-bound one.
> - $\tau$ — the size of the sliding window of the bandit, in episodes: $160$ for the actors and $3600$ for the evaluator in the source's experiments.

```quote
We propose Agent57, the first deep RL agent that outperforms the standard human benchmark on all 57 Atari games. To achieve this result, we train a neural network which parameterizes a family of policies ranging from very exploratory to purely exploitative. We propose an adaptive mechanism to choose which policy to prioritize throughout the training process. Additionally, we utilize a novel parameterization of the architecture that allows for more consistent and stable learning.
```

## Remarks

- The source writes the policy as `π`, the observation as `x`, the policy index as `j` and the episode return of the bandit as `R^e_k`. This note keeps the policy of [[Cost of a sequential policy]] and of [[Conservative Q-learning]], writing it $g$, because `π` is the wiki's circle constant; the state, the action and the reward keep the wiki's letters $s$, $a$ and $r$ as in [[Deep Q-network]]; the policy index is written $q$ because the source's `j` and the wiki's $m$ are both reserved letters; the bandit arm and the episode return are written $G_{k}$ and $Y^{\text{e}}_{k}$ because the source writes them as `J_k` and `R^e_k`, and `R` is the wiki's risk.
- `world-model`, `trust-region` and `baseline` are left empty: the source states none of them in words. It learns no model of the environment's transitions; the components it trains to compute the intrinsic reward are a [[Random network distillation]] network and an inverse dynamics model, neither of them a model of the environment; and the actor's action is greedy with respect to $Q$ with no step kept close to a previous policy. None of these three is stated as a property, so they are not filled.
- `on-policy` is false and `value-function` is true: the actors act with $\varepsilon_{l}$-greedy policies while the learner trains on sequences sampled from the prioritized replay buffer, and the quantity the agent learns is the action value $Q(s,a,q;\theta)$.
- The architecture is a recurrent network; the source says so in words — the network is recurrent (Section 2) and its recurrent state is the hidden state of an LSTM (Appendix E) — and shows it in the figures of Appendix F, which the text gives only as captions; it gives the implementation's numbers in Appendix E: a trace length of $160$ with a replay period of $80$, a target network updated every $1500$ steps, Adam for all losses, and $256$ actors.
- The values of $\beta_{q}$ and $\gamma_{q}$ are fixed by the source's Appendix G: $\beta_{q} = 0$ for $q = 0$, $\beta_{q} = 0.3$ for $q = N-1$ and a sigmoid in between; $\gamma_{0} = 0.9999$, $\gamma_{1} = 0.997$ and $\gamma_{2} = 0.99$ set the discount schedule. The meta-controller uses a window of $\tau = 160$ episodes and $\varepsilon = 0.5$ for the actors, and $\tau = 3600$ episodes and $\varepsilon = 0.01$ for the evaluator.
- The source names the agent after its result: the improvements over [[Never Give Up]] — a different parameterisation of the state-action value function, a meta-controller that dynamically adapts the novelty preference and the discount, and a longer backprop-through time window — "collectively transform it into the most general Atari 57 agent", which is why it is called Agent57. The source lists these three and no fourth; the higher discounts of the family are part of the setting they run in, which the source says differs from NGU's to allow for higher values, but it does not count them among the improvements it names.