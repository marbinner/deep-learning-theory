---
type: definition
kind: procedure
summary: A depth-first search that, before each move, first looks for an unvisited child from which the goal is within a given number of steps, and otherwise follows the ordinary rule.
source: "[[ma2026transformers]]"
locator: "Definition 3.7"
uses: ["[[Depth-first search on a directed graph as a token sequence]]"]
review: draft
---

Fix an order of the vertices and a radius $r\ge0$. At each step of a [[Depth-first search on a directed graph as a token sequence|depth-first search]], consider the unvisited children of the current vertex from which a directed path of at most $r$ edges leads to the goal. If there are any, move to the first of them. Otherwise move to the first unvisited child, and if there is none, step back to the stack parent.

```quote
first consider the unvisited children $v$ with $(u\to v)\in{\mathcal{E}}$ and $\operatorname{dist}_{{\mathcal{G}}}(v,n_{\text{Tar}})\leq L-1$. If this set is nonempty, move to its first vertex in the fixed order. Otherwise, apply the ordinary DFS rule
```

> [!notation]
> - $r$ — the radius of the look-ahead, in edges counted from the child.

## Remarks

- The source writes the horizon as `L`, counted from the current vertex, so that `L = r + 1`.
- The test is a yes or no for each child. Among the children that pass it, the rule takes the first and not the one nearest to the goal. Distances are measured in the whole graph, including vertices that have been visited.
