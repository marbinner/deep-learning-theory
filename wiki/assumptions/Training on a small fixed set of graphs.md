---
type: assumption
summary: The training set is a small fixed collection of graphs chosen by the source, not a sample from a distribution over graphs.
axis: data
source: "[[nerem2025graph]]"
locator: "Eq. (6) and Section 2.3"
review: draft
---

The training set $\mathscr{G}_{\mathrm{train}}$ is a small fixed collection of graphs chosen by the source, not a sample from a distribution over graphs. In the theorems of [[nerem2025graph]] it must contain the constructed set $\mathscr{G}_K$ of $K+1$-edge path graphs with edge weights in $\{0, 1, \dots, 2K\} \times \{0, 2K+1\}$, together with one further instance shown in the source's Figure 2, and its $M$ reachable nodes are finite.

> [!notation]
> - $\mathscr{G}_{\mathrm{train}}$ — the training set of graphs.
> - $\mathscr{G}_K$ — the constructed set of $K+1$-edge path graphs that the training set must contain.
> - $M$ — the total number of nodes reachable from the source over the training set.

```quote
Now we move to our main result. This time, we consider a full MinAgg GNN as given by Def. A.1 To train this model, we again use a small number of simple graphs. The training set contains [...] where $\mathscr{G}_{\text{scale},K}$ contains all path graphs of the form $P^{(1)}_{K+1}(a,0,\dots,0,b,0,\dots,0)$ for $(a,b)\in\{0,1,\dots,2K\}\times\{0,2K+1\}\}$ ( $b$ is the weight of the $k$th edge). The training instance $H^{(0)}_{K}$, is shown in Fig. 2.
```

## Remarks

- The condition is about how the training set is chosen, not about its size alone: a sample drawn from a distribution over graphs does not meet it, and a guarantee that holds on every graph rests on the source choosing the set to cover the cases of the proof.
- The source allows $\mathscr{G}_{\mathrm{train}}$ to be larger than $\mathscr{G}_K$ but notes that the extra examples dilute the training signal from $\mathscr{G}_K$, and so the strongest bound is at $\mathscr{G}_{\mathrm{train}} = \mathscr{G}_K$ (Section 2.3).