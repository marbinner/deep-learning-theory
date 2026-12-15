---
type: assumption
summary: "A dataset of trajectories is compliant with an MDP when, given the past and the current state-action pair, its reward and next state follow the MDP's reward and transition kernel."
axis: data
source: "[[jin2020pessimism]]"
locator: "Definition 2.1 and Assumption 2.2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

A dataset $D$ of $N$ trajectories $\{(s_h^\tau,a_h^\tau,r_h^\tau)\}_{\tau,h}$ is **compliant** with an episodic Markov decision process when, at every step $h$ of every trajectory $\tau$, conditioned on the history and the current state-action pair $(s_h^\tau,a_h^\tau)$, the reward $r_h^\tau$ and next state $s_{h+1}^\tau$ have the distribution given by the reward function and transition kernel of the MDP at that pair. The trajectories may be collected adaptively or even interdependently across $\tau$, as long as each transition has the right conditional distribution.

```quote
#### Definition 2.1 (Compliance) .

For a dataset $\mathcal{D}=\{(x_{h}^{\tau},a_{h}^{\tau},r_{h}^{\tau})\}_{\tau,h=1}^{K,H}$, let $\mathbb{P}_{\mathcal{D}}$ be the joint distribution of the data collecting process. We say $\mathcal{D}$ is compliant with an underlying MDP $({\mathcal{S}},\mathcal{A},H,\mathcal{P},r)$ if

$\displaystyle\mathbb{P}_{\mathcal{D}}\big(r_{h}^{\tau}=r^{\prime},x_{h+1}^{\tau}=x^{\prime}\,\big|\,\{(x_{h}^{j},a_{h}^{j})\}_{j=1}^{\tau},\{(r_{h}^{j},x_{h+1}^{j})\}_{j=1}^{\tau-1}\big)$

$\displaystyle\quad=\mathbb{P}\bigl(r_{h}(s_{h},a_{h})=r^{\prime},s_{h+1}=x^{\prime}\,\big|\,s_{h}=x_{h}^{\tau},a_{h}=a_{h}^{\tau}\bigr)$

(2.7)

for all $r^{\prime}\in[0,1]$ and $x^{\prime}\in{\mathcal{S}}$ at each step $h\in[H]$ of each trajectory $\tau\in[K]$. Here $\mathbb{P}$ on the right-hand side of Equation (2.7) is taken with respect to the underlying MDP.
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $N$ — the number of trajectories.
> - $T$ — the horizon of an episode
> - $s$ — a state of the MDP.
> - $\mathcal{S}$ — the finite state space.
> - $h$ — a step index of an episode.
> - $\tau$ — a trajectory index.
> - $a$ — an action available at a state.

## Remarks

- The source writes the horizon as `H`, the states as `x`, and the dataset as `\mathcal{D}`; this note writes them $T$, $s$ and $D$, because $H$ is the Hessian, $x$ an input and $\mathcal{D}$ the data distribution.
- The source's Assumption 2.2 says exactly that the dataset is compliant with the underlying MDP; the paper calls this weaker than requiring a fixed behavior policy, since actions can be chosen adaptively.
- Compliance says nothing about coverage: the data may never visit the optimal policy's state-action pairs, and the paper does not require uniform coverage in Theorem 4.4.
- In a discounted MDP the same condition is a special case with infinite horizon and a discount factor.