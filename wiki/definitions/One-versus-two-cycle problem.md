---
type: definition
kind: object
axis: [data, target]
summary: The task of deciding whether an $N$-node graph is a single cycle of length $N$ or two disjoint cycles of length $N/2$.
source: "[[yehudai2025depth]]"
locator: "Section 4.1"
review: draft
---

The **one-versus-two-cycle problem** takes as input a graph on $N$ nodes — in the source, an undirected graph — and asks which of two cases holds: the graph is one cycle of length $N$, or it is two cycles each of length $N/2$. The target is a binary decision between the two cases. The source writes the number of nodes as `n`; this note writes it $N$.

```quote
Previous works on the connection between the MPC model and transformers have shown conditional lower bounds for solving certain tasks. One such lower bound includes the $1$ vs. $2$ cycle problem. Namely, determine whether an $n$-node graph is one cycle of length $n$ or two cycles of length $\frac{n}{2}$.
```

> [!notation]
> - $N$ — the number of nodes of the graph; the source writes it `n`.

## Remarks

- The source cites Conjecture 13 of Sanford et al. (2024a) for the conjectured hardness of the problem in the MPC model: an MPC protocol with memory per machine that is any power of $N$ below one cannot distinguish the two cases unless it uses $\Omega(\log N)$ communication rounds. The source notes that this implies a transformer with embedding dimension any power of the graph size below one cannot solve the task unless its number of communication rounds, and hence its depth, is $\Omega(\log N)$ (Section 4.1).
- In Appendix B.1 of the source the problem is stated formally; the source notes there that the conjecture applies to undirected graphs (Section C.2).
