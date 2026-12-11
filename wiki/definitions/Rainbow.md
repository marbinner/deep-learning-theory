---
type: definition
kind: procedure
family: rl-algorithm
summary: "An off-policy, value-based agent that integrates six extensions of DQN — double Q-learning, prioritized replay, dueling networks, multi-step returns, distributional reinforcement learning and Noisy Nets — into one training procedure."
axis: algorithm
source: "[[hessel2018rainbow]]"
locator: "Section 'The Integrated Agent'"
approach: value-based
on-policy: no
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: [discrete]
built-from: ["[[Deep Q-network]]", "[[Distributional reinforcement learning]]", "[[Dueling network]]"]
review: draft
---

**Rainbow** is a value-based, off-policy agent of the [[Q-learning]] family that integrates six extensions of [[Deep Q-network]] into a single training procedure: [[Double DQN|double Q-learning]], [[Prioritized experience replay|prioritized replay]], the [[Dueling network]] architecture, multi-step returns, [[Distributional reinforcement learning]], and Noisy Nets. The agent represents the distribution of the return by probability masses on a fixed support $\bm{z}$ of $N_{\mathrm{atoms}}$ atoms, and the target of the update at time $t$ is the pair the paper writes,

$$Z_{t}=\left(R_{t}^{(h)}+\gamma_{t}^{(h)}\bm{z},\;\bm{q}_{\bar{\psi}}(S_{t+h},a^{\star}_{t+h})\right),$$

whose first entry is the support $\bm{z}$ shifted by the truncated $h$-step discounted return $R_{t}^{(h)}=\sum_{k=0}^{h-1}\gamma_{t}^{(k)}r_{t+k+1}$, with $r_{t+k}$ the reward received at step $t+k$ and $\gamma_{t}^{(k)}$ the product of the discount factors of the $k$ steps, and whose second entry is the vector of probability masses the target network with parameters $\bar{\psi}$ — a periodic copy of the online network that is not directly optimized — places on the atoms at the state $S_{t+h}$ $h$ steps after $S_{t}$ and at the bootstrap action $a^{\star}_{t+h}$: the greedy action of $S_{t+h}$, selected by the online network and evaluated by the target network, as double Q-learning does. The loss minimized at a transition is the Kullback–Leibler divergence between the projected target distribution and the distribution the network itself produces,

$$D_{\mathrm{KL}}\left(\Phi_{\bm{z}}Z_{t}\,\Vert\,\Phi_{\bm{z}}\bm{q}_{\psi}(S_{t},a_{t})\right),$$

where $\Phi_{\bm{z}}$ projects a distribution onto the fixed support $\bm{z}$ and $\bm{q}_{\psi}(S_{t},a_{t})$ is the vector of probability masses the online network with parameters $\psi$ places on the atoms at the state $S_{t}$ and the action $a_{t}$ taken at time $t$. Transitions are replayed with probability proportional to the $h$-step loss raised to a power $\omega$, and the network is a dueling architecture adapted to return distributions — a shared representation feeding a value stream with $N_{\mathrm{atoms}}$ outputs and an advantage stream with $N_{\mathrm{atoms}}\times N_{\mathrm{actions}}$ outputs, aggregated and passed through a softmax per action — whose linear layers are all noisy, with factorised Gaussian noise. In its experiments the agent acts fully greedily with respect to the noisy network (exploration rate $0$, Section "Hyper-parameter tuning"), in place of the $\varepsilon$-greedy policy DQN uses. The paper measures the agent on the 57 Atari 2600 games of the [[Arcade Learning Environment]], where it reports a median human-normalized score of 223% with no-op starts and 153% with human starts for the best agent snapshot at the end of training.

> [!notation]
> - $h$ — the horizon of the multi-step target: the number of steps the truncated return is summed over. The source writes the horizon `n`; this note writes $h$, because $n$ is the wiki's number of training examples.
> - $\psi$ — the parameters of the online network; $\bar{\psi}$ the parameters of the target network, a periodic copy of the online network that is not directly optimized.
> - $Z$ — the target of the update: the pair the paper writes for the target distribution, its first entry the support shifted by the truncated return and its second the target network's probability masses at the bootstrap action; $Z_{t}$ is this pair at time $t$.
> - $\bm{z}$ — the support of the value distribution: the fixed vector of $N_{\mathrm{atoms}}$ atom values.
> - $\Phi_{\bm{z}}$ — the projection of a distribution onto the fixed support $\bm{z}$.
> - $\bm{q}_{\psi}(s,a)$ — the vector of probability masses the network with parameters $\psi$ places on the atoms of the support for a state $s$ and an action $a$; $\bm{q}_{\bar{\psi}}(S_{t+h},a^{\star}_{t+h})$ is the target network's such vector at the bootstrap action.
> - $N_{\mathrm{atoms}}$ — the number of atoms of the support; $N_{\mathrm{actions}}$ the number of actions of the environment.
> - $\omega$ — the exponent of the priority of a transition: the replay probability is proportional to the $h$-step loss raised to this power.

```quote
In this paper we integrate all the aforementioned components into a single integrated agent, which we call Rainbow. [...] First, we replace the 1-step distributional loss (3) with a multi-step variant. [...] We construct the target distribution by contracting the value distribution in $S_{t+n}$ according to the cumulative discount, and shifting it by the truncated $n$-step discounted return. [...] We combine the multi-step distributional loss with double Q-learning by using the greedy action in $S_{t+n}$ selected according to the online network as the bootstrap action $a^{*}_{t+n}$, and evaluating such action using the target network. [...] In standard proportional prioritized replay [2015] the absolute TD error is used to prioritize the transitions. [...] However, in our experiments all distributional Rainbow variants prioritize transitions by the KL loss, since this is what the algorithm is minimizing. [...] The network architecture is a dueling network architecture adapted for use with return distributions. [...] We then replace all linear layers with their noisy equivalent described in Equation (4).
```

## Remarks

- The quote is from [[hessel2018rainbow]], Section "The Integrated Agent": the passages that say the agent integrates the six components, replace the one-step distributional loss with the multi-step one, combine it with double Q-learning, prioritize by the KL loss, use the dueling architecture adapted to return distributions, and make all linear layers noisy. The quote keeps the paper's notation, which this note translates: `S` for the state (written $s$), `d` for the return distribution (written $Z$), `n` for the horizon of the multi-step target (written $h$), `\overline{\theta}` for the target parameters (written $\bar{\psi}$), `\bm{p}` for the probability masses (written $\bm{q}$), and `N_{\text{atoms}}` for the number of atoms (written $N_{\mathrm{atoms}}$).
- The six components and their sources, as the paper's Section "Extensions to DQN" names them: double Q-learning ([2010], combined with DQN in [2016]); prioritized experience replay ([2015]); the dueling network architecture ([2016], the entry [[Dueling network]]); multi-step returns, from forward-view multi-step targets ([1988], as used in A3C); distributional reinforcement learning, the categorical algorithm of [2017], the entry [[Distributional reinforcement learning]]; and Noisy Nets ([2017] Fortunato et al., "Noisy networks for exploration", CoRR abs/1706.10295), which replaces a linear layer by a deterministic and a noisy stream. The wiki has no entry for Noisy Nets.
- The catalogue properties follow from what the source states: value-based — the paper focuses on "value-based methods in the Q-learning family" (Section "Discussion") — and, by the replay buffer and target network it keeps from DQN (Sections "Deep reinforcement learning and DQN" and "The Integrated Agent"), off-policy; the action space of its experiments, the Atari 2600 games, is discrete (Section "Evaluation Methodology"). The agent learns the distribution of the return, recorded here as `value-function: yes` as the sibling entry [[Distributional reinforcement learning]] does. The agent has no trust region and subtracts no baseline from the return.
- `built-from` names the entries whose definitions the agent builds on: the agent is a DQN trained with the distributional approach on a dueling architecture. The wiki has no entries yet for [[Double DQN]] and [[Prioritized experience replay]], planned on [[Reinforcement learning]], and none for multi-step returns or for Noisy Nets; those components are named in the statement and left out of the properties.
- The paper's dueling equation subtracts the mean advantage, and its integrated-agent formula aggregates the two streams per atom and passes them through a softmax. The paper trains the agent with the Adam optimizer, a learning rate of one quarter of the DQN learning rate, a priority exponent of $0.5$, an importance-sampling exponent annealed from $0.4$ to $1.0$, a multi-step horizon `n=3`, $51$ atoms and value support $[-10,10]$, and starts learning after $80$K frames (Table 1 and Section "Hyper-parameter tuning"); these are hyper-parameters of the experiments and not of the definition.
- The paper's ablation study reports that prioritized replay and multi-step learning are the two most crucial components of the agent in this combination, that the distributional component matters after the first 40 million frames, that Noisy Nets improve the median score, and that dueling and double Q-learning show no significant difference in median performance, the paper observing that with the value support clipped to $[-10,10]$ the actual returns often fall outside it, which leads to underestimated returns, and hypothesizing that the clipping counteracts the overestimation bias of Q-learning (Section "Analysis"). The paper states no theory for the integrated agent.