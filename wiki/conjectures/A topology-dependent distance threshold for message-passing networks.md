---
type: conjecture
summary: "For a graph and bounds on Lipschitz regularity and width, there is a topology-dependent distance beyond which no number of layers lets a message-passing network solve a task with interactions at that distance."
status: open
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Section 4.2"
assumes: ["[[Message-passing network with residual and aggregation weights]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Given a graph $G$ and bounds on the Lipschitz regularity and the width $m$ of a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]], there is a distance threshold $\tilde{r}$ depending on the topology of $G$ such that if a task has interactions at distance $r > \tilde{r}$, no number of layers allows the message-passing network class to solve it.

> [!notation]
> - $r$ — the graph distance between two nodes of $G$.
> - $\tilde{r}$ — the distance threshold, depending on the topology of $G$, beyond which the source conjectures no number of layers suffices.

```quote
Given a graph $\mathsf{G}$, and bounds on the Lipschitz regularity and width, we conjecture though that there exists $\tilde{r}$, depending on the topology of $\mathsf{G}$, such that if the task has interactions at distance $r>\tilde{r}$, no number of layers can allow the $\mathsf{MPNN}$ class to solve it. This is left for future work.
```

## Remarks

The source states this conjecture at the end of Section 4.2, after proving the shallow-depth over-squashing bound and the deep vanishing-gradient bound: shallow networks are limited by the graph distance and deep networks by vanishing gradients, leaving a possible intermediate regime of depth that the source leaves open. The conjecture is about the whole message-passing network class under bounds on width and Lipschitz regularity, not about a particular training algorithm, and it names no noise model or narrow cut.
