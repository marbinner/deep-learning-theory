---
type: assumption
axis: regime
summary: The number of vertices is fixed, in training and in use, and the training time is beyond a threshold that depends on the graph and on the start.
source: "[[ma2026transformers]]"
locator: "Theorem 4.2"
review: draft
---

The number $N$ of vertices of the graphs is fixed. It is the same when the [[Two-head linear attention search layer on a fixed copy layer|search layer]] is trained and when it is used. The training time $t$ satisfies $t\ge t_\star$. The threshold $t_\star$ depends only on $N$, on the number of children in the training graph and on the starting values.

```quote
there exist $t_{\ast}$ and $C_{N,K}$, depending only on $N,K,c_{0},c_{0}^{\prime}$, such that for all $t\geq t_{\ast}/\alpha$,
```

> [!notation]
> - $N$ — the number of vertices of the graph.
> - $t_\star$ — the time after which the statement holds.

## Remarks

- The source gives no value for the threshold. In its simulations, the rate of the theorem sets in later when $N$ is larger (Appendix C.2).
- It is weaker than [[Infinite training time]]: the statement is about every late time and not only about a limit.
