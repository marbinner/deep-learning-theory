---
type: definition
kind: object
summary: "One learning problem of a distribution of tasks: a loss, the distribution the inputs are drawn from, and the inputs themselves."
axis: data
source: "[[finn2017model]]"
locator: "Section 2.1"
review: draft
---

A **task** $\mathcal{T}_i$ is a learning problem: it fixes the loss $\ell_{\mathcal{T}_i}$ by which the learner's outputs on the task's inputs are scored, and the distribution $q_i$ that those inputs are drawn from. A task instance is $K_{\mathrm{ep}}$ inputs together with the feedback $\ell_{\mathcal{T}_i}$ that the learner's outputs on them receive. A task may be sequential, with inputs arriving as a trajectory of length $K_{\mathrm{ep}}$ whose next step depends on the previous inputs and actions; in i.i.d. supervised learning each input is one example and $K_{\mathrm{ep}} = 1$.

```quote
Formally, each task $\mathcal{T}=\{\mathcal{L}(\mathbf{x}_{1},\mathbf{a}_{1},\dots,\mathbf{x}_{H},\mathbf{a}_{H}),q(\mathbf{x}_{1}),q(\mathbf{x}_{t+1}|\mathbf{x}_{t},\mathbf{a}_{t}),H\}$ consists of a loss function $\mathcal{L}$, a distribution over initial observations $q(\mathbf{x}_{1})$, a transition distribution $q(\mathbf{x}_{t+1}|\mathbf{x}_{t},\mathbf{a}_{t})$, and an episode length $H$. [...] In i.i.d. supervised learning problems, the length $H\!=\!1$.
```

> [!notation]
> - $\mathcal{T}_i$ — task $i$: one learning problem, drawn from a distribution over tasks.
> - $q_i$ — the distribution that the inputs of task $i$ are drawn from.
> - $K_{\mathrm{ep}}$ — the episode length: the number of inputs a task presents to the learner.

## Remarks

- The source writes the task as a tuple with a loss `L_{\mathcal{T}}`, an input distribution `q` and an episode length `H`; this note writes the loss $\ell_{\mathcal{T}_i}$, because the wiki uses `L` for the depth, and the episode length $K_{\mathrm{ep}}$, because the wiki uses `H` for the Hessian, and leaves the sequential parts out of the notation, because the statements of this wiki that use tasks state them for the i.i.d. supervised case.
- [[collins2020task]] define a task differently, as a distribution over task instances, each instance a train batch and a test batch of i.i.d. points from one distribution over inputs and labels, with no loss or transition distribution of its own.
- A distribution over tasks fixes how the tasks are weighted and how many there are; the statements of this wiki that need it link to [[Common input distribution across tasks]] and [[Task diversity]], whose tasks are tasks in this sense.
