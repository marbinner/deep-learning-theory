---
type: definition
kind: quantity
summary: "The expected number of steps a simple random walk starting at one node takes to visit another node."
source: "[[digiovanni2023oversquashing]]"
locator: "Section 5.1"
review: draft
---

On a graph $G$ as in [[Message-passing network with residual and aggregation weights]], a simple random walk moves from each node to a uniformly chosen neighbor at every step. The **access time** $T(v,u)$ from node $v$ to node $u$ is the expected number of steps before a walk starting at $v$ first visits $u$; the source also calls it the hitting time.

> [!notation]
> - $T(v,u)$ — the access time from $v$ to $u$, the expected number of steps for a simple random walk starting at $v$ to reach $u$; the source writes it `\mathsf{t}(v,u)`.

```quote
The access time $\mathsf{t}(v,u)$ (also known as hitting time) is the expected number of steps
before node $u$ is visited for a RW starting from node $v$.
```

## Remarks

The access time of an ordered pair is in general not symmetric; the sum of the two access times is the [[Commute time of a random walk|commute time]].
