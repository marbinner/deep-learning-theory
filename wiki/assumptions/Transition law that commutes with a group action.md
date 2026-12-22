---
type: assumption
summary: A Markov process started from a transformed state has the law of the transformed process, for every element of a group that acts on the states.
axis: [data, algorithm]
source: "[[liao2009decomposition]]"
locator: "Section 2, Eq. (2)"
review: draft
---

Let $\theta_t$ be a Markov process, in continuous or in discrete time, on a set of states on which a group $G$ acts. Its transition law **commutes with the action** if

$$\mathbb{P}\bigl( \theta_{t+s} \in \vartheta \cdot E \mid \theta_t = \vartheta \cdot \theta \bigr) = \mathbb{P}\bigl( \theta_{t+s} \in E \mid \theta_t = \theta \bigr)$$

for every state $\theta$, every measurable set $E$ of states, every $\vartheta \in G$ and all times $t, s \ge 0$. The process started at $\vartheta \cdot \theta$ is then, in law, the process started at $\theta$ moved by $\vartheta$.

```quote
We will assume the Markov process $x_{t}$ or equivalently its transition semigroup $P_{t}$ is $K$-invariant in the sense that

$$\forall f\in C_{b}(X)\ {\rm and}\ k\in K,\ \ \ \ P_{t}(f\circ k)=(P_{t}f)\circ k.$$ (2)

This means that for $k\in K$, $kx_{t}$ is the same Markov process started at $kx_{0}$ (in the sense of distribution).
```

> [!notation]
> - $G$ — a group that acts on the states of the process.
> - $\vartheta$ — an element of the group $G$; $\vartheta \cdot \theta$ is the state it moves $\theta$ to.
> - $E$ — a measurable set of states, and $\vartheta \cdot E$ the set of states it is moved to.
> - $s$ — a length of time.

## Remarks

- The source states the condition for processes in continuous time. For a chain in discrete time it is enough to ask it of one step.
- For training, the state is the parameter vector and, if the optimizer has a memory, its buffers. The randomness is that of the sampled data.
- This is a condition on the update and on the law of the data together. It is stronger than a loss that is [[Loss invariant under a group action on the parameters|invariant under the action]]: the update has to commute with the action too, which gradient descent does for orthogonal actions and not, for example, for rescalings.
- For the group of permutations of the coordinates a chain with this property is called exchangeable ([[wang2017scaling]], Section III-A).
