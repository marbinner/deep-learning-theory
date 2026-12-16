---
type: assumption
axis: regime
summary: "The message-passing network is evaluated at a number of layers comparable to the graph distance between the nodes of interest, the shallow-diameter regime."
source: "[[digiovanni2023oversquashing]]"
locator: "Section 4.1"
review: draft
---

A [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] is evaluated at a number of layers $L$ comparable to the graph distance $r$ between the two nodes whose interaction matters: the depth is $r+k$ layers for an integer $k$ with $0 \le k < r$. The source calls this the shallow-diameter regime, since the number of layers is comparable to the diameter of the graph.

> [!notation]
> - $r$ — the graph distance between two nodes of $G$.

```quote
Consider the scenario above, with two nodes $v,u$, whose interaction is important for the task, at distance $r$. We first focus on the regime $m\sim r$. We refer to this as the shallow-diameter regime, since the number of layers $m$ is comparable to the diameter of the graph.
```

## Remarks

The source writes the number of layers as `m` and calls the regime $m \sim r$; this note writes the depth as $L$ and states the quantitative form $L = r+k$ with $0 \le k < r$ used in Theorem 4.1.
