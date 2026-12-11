---
type: definition
kind: procedure
family: rl-algorithm
summary: "A distributed off-policy architecture in which many actors fill one shared replay memory with prioritized transitions and a single learner updates the network from batches sampled from it."
axis: algorithm
source: "[[horgan2018distributed]]"
locator: "Section 3, Algorithms 1 and 2"
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: [discrete, continuous]
built-from: ["[[Prioritized experience replay]]", "[[Deep Q-network]]", "[[Deep deterministic policy gradient]]"]
review: draft
---

**Ape-X**, distributed prioritized experience replay, is an off-policy reinforcement learning architecture that extends [[Prioritized experience replay|prioritized experience replay]] to the distributed setting and separates acting from learning: many actors, each with its own instance of the environment and a copy of the current network parameters, generate transitions and add them to one shared replay memory together with priorities that they compute themselves, while a single learner samples batches from that memory, updates the network, and writes back the priorities of the transitions that it sampled. A transition $k$ is sampled with probability

$$\mathbb{P}(k) = \frac{c_k^{\alpha}}{\sum_{j} c_j^{\alpha}},$$

where $c_k = \lvert \delta_k \rvert$ is its priority, the absolute temporal-difference error of the transition, and $\alpha$ is the priority exponent, with $\alpha = 0$ recovering uniform sampling. The learner applies whatever off-policy learning rule the framework is combined with — in the paper the multi-step double-Q rule of Ape-X DQN or the deterministic policy gradient of Ape-X DPG — and the actors periodically copy the latest parameters from the learner.

> [!notation]
> - $c_k$ — the priority of transition $k$: the absolute temporal-difference error that the transition was given.
> - $\delta_k$ — the temporal-difference error of transition $k$ under the network that evaluates it.
> - $\alpha$ — the priority exponent: how strongly the sampling favours transitions with a large priority.
> - $\varepsilon$ — the probability of a random action in an $\varepsilon$-greedy behaviour policy.

```quote
In this paper we extend prioritized experience replay to the distributed setting and show that this is a highly scalable approach to deep reinforcement learning. We introduce a few key modifications that enable this scalability, and we refer to our approach as Ape-X. As in Gorila (Nair et al., 2015), we decompose the standard deep reinforcement learning algorithm into two parts, which run concurrently with no high-level synchronization. The first part consists of stepping through an environment, evaluating a policy implemented as a deep neural network, and storing the observed data in a replay memory. We refer to this as acting. The second part consists of sampling batches of data from the memory to update the policy parameters. We term this learning.
```

## Remarks

- The source writes the priority of a transition as `p_k`, its temporal-difference error as `δ_k` and the priority exponent as `α`; this note writes the priority $c_k$, because $p$ is the wiki's number of parameters, and keeps $\alpha$ as the source writes it.
- The actors compute the initial priority of each transition online, from the copy of the network that they used to act. The paper says that this differs from Prioritized DQN, which initializes the priority of a new transition to the largest priority seen so far and updates it only once it is sampled: with many actors that rule would focus the learner myopically on recent data, which has the largest priority by construction (Section 3).
- Ape-X DQN combines the architecture with double Q-learning, multi-step bootstrap targets and a dueling architecture: the learner fits the action value of each sampled transition to a multi-step return whose bootstrap is the value that the target network gives to the action that the online network would choose, and the source uses targets over three steps in its Atari experiments (`n=3`); multi-step returns are truncated when an episode ends sooner (Section 3.1 and Appendix C).
- Ape-X DPG combines it with DDPG: a separate policy network and a Q-network are optimized by different losses on the sampled experience, and the policy follows the gradient of the Q-value of its action (Section 3.2).
- In the Atari experiments, 360 actor machines, each using one CPU core, ran at about 139 frames per second; each actor buffered up to 100 transitions and sent them asynchronously in batches of 50 to a replay memory that was soft-limited to 2 million transitions; the single learner prefetched up to 16 batches of 512 transitions and computed updates for 19 such batches each second; data was sampled with priority exponent 0.6 and importance-sampling exponent 0.4; actors copied the parameters every 400 frames, and each ran an $\varepsilon$-greedy policy with a different $\varepsilon$ over a range (Section 4.1). In the continuous-control experiments, 64 actors generated the data for a replay of $10^6$ transitions, from which the learner processed 86 batches of 256 transitions per second; the replay sampled and evicted transitions with priority exponents 0.6 and $-0.4$ (Section 4.2 and Appendix D).
- The family's `approach` takes one value, but the paper applies the framework to two learning rules, a value-based one (DQN) and an actor-critic one (DDPG); the note leaves it empty, and `built-from` names both rules and the prioritized replay that the framework shares data through.
