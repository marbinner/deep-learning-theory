---
type: assumption
summary: Identical node features, and the four degree features of each training graph span R to the fourth over the training set.
axis: data
source: "[[xu2021how]]"
locator: "Theorem 3 and Appendix B.5"
review: draft
---

The training set is a finite collection $\{(G_i, \mu(G_i))\}_{i=1}^n$ of graph-target pairs with identical node features, where $\mu$ is the max degree and $\nu$ the min degree. The four features of a graph $G_i$,

$$\mu(G_i), \quad \nu(G_i), \quad \mu(G_i) \cdot N^{\max}_i, \quad \nu(G_i) \cdot N^{\min}_i,$$

span $\mathbb{R}^4$ over the training set: as vectors indexed by $i$ they are linearly independent. Here $N^{\max}_i$ and $N^{\min}_i$ are the numbers of nodes of $G_i$ that attain the max and the min degree.

> [!notation]
> - $\mu$ — the max degree of a graph, the target function.
> - $\nu$ — the min degree of a graph.
> - $G_i$ — the $i$-th training graph.
> - $N$ — the number of nodes of $G_i$ that attain the max degree ($N^{\max}_i$) or the min degree ($N^{\min}_i$); the source writes it with a superscript.

```quote
Recall that the underlying reasoning function, maximum degree, is

$\displaystyle g(G)=\max_{u\in G}\bm{h}_{u}.$

We formulate the constrained optimization problem, i.e., min-norm solution in GNTK feature space that fits all training data, as [...] By standard theory of linear systems, there exist $\lambda_{i}$ to solve Eqn. 73 if there are at least four training data $G_{i}$ whose following vectors linear independent

$\displaystyle\begin{pmatrix}\sum_{u\in G_{i}}\bm{h}_{u}\cdot\mathbb{I}\left(u=\arg\max\limits_{v\in G_{i}}\bm{h}_{v}\right)\\
\sum_{u\in G_{i}}\bm{h}_{u}\cdot\mathbb{I}\left(u=\arg\min\limits_{v\in G_{i}}\bm{h}_{v}\right)\\
\max\limits_{u\in G_{i}}\bm{h}_{u}\\
\min\limits_{u\in G_{i}}\bm{h}_{u}\end{pmatrix}=\begin{pmatrix}\max\limits_{u\in G_{i}}\bm{h}_{u}\cdot N^{\max}_{i}\\
\min\limits_{u\in G_{i}}\bm{h}_{u}\cdot N^{\min}_{i}\\
\max\limits_{u\in G_{i}}\bm{h}_{u}\\
\min\limits_{u\in G_{i}}\bm{h}_{u}\end{pmatrix}$
```

## Remarks

- The condition is the data half of [[One-layer max-readout GNNs learn the max degree when the training features span R to the fourth]]: the proof of that theorem solves a linear system whose four rows are exactly the features above, so the system has a solution — and the min-norm interpolant is the max degree function — when at least four training graphs make these vectors independent.
- The condition is violated when all training graphs have the same max or min node degree, for example when they are drawn from path, regular, cycle or ladder families (Section 4.2 of the source).
- The condition speaks of the degrees and their counts, the local statistics of the training graphs the question of [[Extrapolation to larger graphs]] asks about; the source does not state it as a condition on other quantities.