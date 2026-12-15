---
type: definition
kind: object
summary: "The marginal probability of one variable in the component of a graphical model obtained by removing one edge, normalized from its partial partition function."
source: "[[zdeborova2016statistical]]"
locator: "Section III.2, Eqs. (58)–(60)"
about: ["[[Cavity method]]"]
review: draft
---

Let a pairwise graphical model live on a graph $G$ with vertex set carrying variables $s_i$, a local weight $\psi_i(s_i)$ at each vertex and a pairwise weight $\psi_{ij}(s_i,s_j)$ on each edge $(ij)\in E$, so that its partition function is

$$Z=\sum_{\{s_i\}}\prod_i \psi_i(s_i)\prod_{(ij)\in E}\psi_{ij}(s_i,s_j).$$

For two adjacent vertices $i$ and $j$, let $Z_{i\to j}(s_i)$ be the partial partition function of the component containing $i$ after the edge $(ij)$ is removed, with the value of $s_i$ held fixed. The **cavity message** from $i$ to $j$ is the normalized probability

$$\nu_{i\to j}(s_i)=\frac{Z_{i\to j}(s_i)}{\sum_{s'} Z_{i\to j}(s')},$$

the marginal distribution of $s_i$ in the absence of the branch through $j$. If $Z_i(s_i)$ is the partition function of the whole graph with $s_i$ fixed, the full marginal of $s_i$ is $\nu_i(s_i)=Z_i(s_i)/\sum_{s'}Z_i(s')$.

```quote
To compute $Z$ on a tree, the trick is to consider instead the
variable $Z_{i\to j}(S_{i})$, for each two adjacent sites $i$ and $j$,
defined as the partial partition function for the sub-tree
rooted at $i$, when excluding the branch directed towards $j$, with a
fixed value $S_{i}$ of the spin variable on the site $i$. [...] Denoting $\eta_{i\to j}(S_{i})$ as the marginal
probability distribution of the variable $S_{i}$ when the edge $(ij)$ has been
removed, we have

$$\eta_{i\to j}(S_{i})=\frac{Z_{i\to j}(S_{i})}{\sum_{S^{\prime}}Z_{i\to j}(S^{\prime})}\,,~~~~~\eta_{i}(S_{i})=\frac{Z_{i}(S_{i})}{\sum_{S^{\prime}}Z_{i}(S^{\prime})}\,.$$
```

> [!notation]
> - $G$ — the graph of the pairwise graphical model: its vertices carry the variables and its edges carry the pairwise weights.
> - $E$ — the set of edges of $G$.
> - $s_i$ — the variable at vertex $i$, taking values in a finite set; a configuration assigns one value to every vertex.
> - $\psi_i$ — the weight of vertex $i$ or of edge $(ij)$: $\psi_i(s_i)$ is the local weight and $\psi_{ij}(s_i,s_j)$ the pairwise weight.
> - $\nu_{i\to j}$ — the cavity message from $i$ to $j$: the normalized marginal of $s_i$ in the component containing $i$ when the edge $(ij)$ is removed; $\nu_i(s_i)$ is the full marginal of $s_i$ in the whole graph.
> - $Z_{i\to j}$ — the partial partition function of that component with $s_i$ fixed; $Z$ is the partition function of the whole model and $Z_i(s_i)$ the partition function of the whole graph with $s_i$ fixed.

## Remarks

- The source writes the spin at site $i$ as `$S_i$`, the number of sites as `N`, and the cavity probability as `$\eta_{i\to j}$`; this note writes the variable $s_i$, because the wiki's $S$ is the training sample, and the message $\nu_{i\to j}$, because the wiki reserves $\eta$ for the learning rate.
- A cavity message is a distribution over the values of one variable, not a scalar. In the Ising spin glass of the source the variable takes the two values $\pm1$, and the message can be parametrized by a single cavity field; the general definition applies to variables taking any finite set of values.
- The name comes from removing one variable or one branch — making a cavity in the graph — and asking for the state of the rest in its absence. The source calls the messages both cavity probabilities and beliefs (Section III.2).
