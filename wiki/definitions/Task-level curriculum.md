---
type: definition
kind: object
summary: "A curriculum for reinforcement learning is a directed acyclic graph over a set of tasks, each vertex mapped to the transition samples it collects; a task-level curriculum has one task per vertex."
source: "[[narvekar2020curriculum]]"
locator: "Definition 2 and Definition 4"
review: draft
---

Let $\mathcal{T}$ be a set of tasks, each a Markov decision process, and let $D$ be the set of all transition samples from tasks in $\mathcal{T}$. A **curriculum** is a directed acyclic graph whose vertices are the tasks or sets of samples the agent is trained on in sequence, with a directed edge from one vertex to another saying that the samples of the tail are trained on before those of the head, and with a mapping from each vertex to the subset of $D$ it collects; all paths terminate on a single sink vertex, the final task. A **task-level curriculum** is a curriculum in which each vertex is associated with samples from a single task in $\mathcal{T}$.

```quote
A curriculum $C=(\mathcal{V},\mathcal{E},g,\mathcal{T})$ is a directed acyclic graph, where $\mathcal{V}$ is the set of vertices, $\mathcal{E}\subseteq\{(x,y)\;|\;(x,y)\in\mathcal{V}\times\mathcal{V}\>\land x\neq y\}$ is the set of directed edges, and $g:\mathcal{V}\to\mathcal{P}(\mathcal{D}^{\mathcal{T}})$ is a function that associates vertices to subsets of samples in $\mathcal{D}^{\mathcal{T}}$ [...]. A task-level curriculum is a curriculum $C=(\mathcal{V},\mathcal{E},g,\mathcal{T})$ where each vertex is associated with samples from a single task in $\mathcal{T}$.
```

> [!notation]
> - $\mathcal{T}$ — the set of tasks a curriculum is built from; each task is a Markov decision process with its own state space, action space, transition function and reward function.
> - $D$ — the set of all transition samples from tasks in $\mathcal{T}$; a sample is a tuple of a state, an action, a reward and the next state. The source writes this set $\mathcal{D}^{\mathcal{T}}$; the wiki reserves the letter $\mathcal{D}$ for the data distribution, so this note writes the set with the plain letter the source gives its elements.

## Remarks

- The definition is of the object a curriculum-learning method produces, not of a specific schedule: the same task may appear at more than one vertex, so tasks can be revisited when the agent's behavior policy has changed (Section 3.1).
- The intermediate tasks of this page's question are the vertices other than the sink; the definition does not say which vertices those are or how they were chosen.
- The source writes the graph with letters for its vertices, edges and mapping; this note describes the graph in words rather than with those letters, because the wiki's notation reserves the letter the source uses for vertices ($\mathcal{V}$) for the variance term of a risk. The source also writes `\mathcal{S}_{i}` for the state space of task $m_{i}$; this note says "state space" in words, and does not use the source's letter for anything of its own.