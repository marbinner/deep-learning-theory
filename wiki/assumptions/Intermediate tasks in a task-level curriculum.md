---
type: assumption
summary: "The curriculum is a task-level curriculum: each vertex of the graph is one task, and the intermediate tasks of the question are the vertices other than the final one."
axis: algorithm
source: "[[narvekar2020curriculum]]"
locator: "Definition 2 and Definition 4"
review: draft
---

The curriculum a method builds is a [[Task-level curriculum]]: each vertex of the graph is a single task from the set of tasks $\mathcal{T}$, and the intermediate tasks of the question are the vertices other than the single sink vertex, on which all paths of the graph terminate.

```quote
A task-level curriculum is a curriculum $C=(\mathcal{V},\mathcal{E},g,\mathcal{T})$ where each vertex is associated with samples from a single task in $\mathcal{T}$. Thus, the mapping function $g$ is defined as $g:\mathcal{V}\to\{\mathcal{D}^{\mathcal{T}}_{i}\;|\;m_{i}\in\mathcal{T}\}$.
```

> [!notation]
> - $\mathcal{T}$ — the set of tasks the curriculum is built from.
> - $g$ — the mapping from each vertex to the samples of the single task it is associated with.

## Remarks

- The assumption fixes the granularity of "intermediate task" on this page: one task per vertex, as in the survey's task-level curricula, rather than a reordering of samples within one task (sample sequencing) or a change of the reward or of the initial and terminal state distributions within one environment (Section 4.2.3).
- The survey's Definition 4 writes the mapping as $g:\mathcal{V}\to\{\mathcal{D}^{\mathcal{T}}_{i}\;|\;m_{i}\in\mathcal{T}\}$; this note quotes it as the source states it.
- Section 4.1 defines task generation as the problem of creating intermediate tasks specifically to be part of a curriculum, and requires that all the generated tasks be relevant to the final task and avoid negative transfer; it does not define an intermediate task as a vertex, and the "final task" of the sentence above is the single sink of Definition 2.