---
type: definition
kind: quantity
summary: "The expected number of steps a simple random walk starting at one node takes to reach another node and return."
source: "[[digiovanni2023oversquashing]]"
locator: "Section 5.1"
review: draft
---

On a graph $G$ as in [[Message-passing network with residual and aggregation weights]], the **commute time** $\tau(v,u)$ between nodes $v$ and $u$ is the expected number of steps for a simple random walk starting at $v$ to reach $u$ and come back to $v$.

> [!notation]
> - $\tau(v,u)$ — the commute time between $v$ and $u$, the expected number of steps for a simple random walk starting at $v$ to reach $u$ and return.

```quote
The commute time instead, represents the expected number of steps in a
RW starting at $v$ to reach node $u$ and come back.
```

## Remarks

The commute time equals the sum of the [[Access time of a random walk|forward and backward access times]] and, by a standard identity cited in the source, equals twice the number of edges times the effective resistance between the two nodes.
