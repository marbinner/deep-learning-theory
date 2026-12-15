---
type: result
summary: "On a tree, the cavity message recursion computes the exact marginals and partition function of a pairwise graphical model, and the Bethe free energy equals the exact free energy."
rigor: proved
kind: theorem
provenance: published
source: "[[zdeborova2016statistical]]"
locator: "Section III.2, Eqs. (58)–(70)"
assumes: ["[[Tree factor graph]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: []
quantity: ["[[Bethe free energy]]"]
uses: ["[[Cavity message]]", "[[Bethe free energy]]"]
models: []
architectures: []
review: draft
---

Let a pairwise graphical model have a [[Tree factor graph|tree factor graph]], with variables $s_i$, local weights $\psi_i$, pairwise weights $\psi_{ij}$, and [[Cavity message|cavity messages]] $\nu_{i\to j}$. On a tree the messages satisfy the belief-propagation recursions

$$\nu_{i\to j}(s_i)=\frac{\psi_i(s_i)}{z_{i\to j}}\prod_{k\in\partial i\setminus j}\left(\sum_{s_k}\nu_{k\to i}(s_k)\psi_{ik}(s_i,s_k)\right),$$

$$\nu_i(s_i)=\frac{\psi_i(s_i)}{z_i}\prod_{j\in\partial i}\left(\sum_{s_j}\nu_{j\to i}(s_j)\psi_{ij}(s_i,s_j)\right),$$

with normalization constants $z_{i\to j}$ and $z_i$. These recursions determine the exact marginal distribution $\nu_i$ of every variable and the partition function

$$Z=\frac{\prod_i z_i}{\prod_{(ij)\in E}z_{ij}},$$

where $z_{ij}=\sum_{s_i,s_j}\nu_{i\to j}(s_i)\nu_{j\to i}(s_j)\psi_{ij}(s_i,s_j)$. Consequently the [[Bethe free energy]] defined from these cavity messages equals the exact free energy $-T\log Z$ of the tree.

```quote
To compute $Z$ on a tree, the trick is to consider instead the
variable $Z_{i\to j}(S_{i})$, for each two adjacent sites $i$ and $j$,
defined as the partial partition function for the sub-tree
rooted at $i$, when excluding the branch directed towards $j$, with a
fixed value $S_{i}$ of the spin variable on the site $i$. [...] On a
tree, these intermediate variables can be exactly computed according to
the following recursion [...] In order to write these equations, the only assumption that
has been made was that, for all $k\neq k^{\prime}\in{\partial i\setminus j}$, $Z_{k\to i}(S_{k})$
and $Z_{k^{\prime}\to i}(S_{k^{\prime}})$ are independent. On a tree, this is
obviously true: since there are no loops, the sites $k$ and $k^{\prime}$ are
connected only through $i$ and we have “cut” this interaction when
considering the partial quantities. [...] We have now entirely solved the problem on a tree.
```

> [!notation]
> - $z_{i\to j}$ — the normalizing constant of the cavity recursion for the message from $i$ to $j$.

## Proof

The source proves the recursion by conditioning on the value of $s_i$ and using the conditional independence of the branches attached to $i$ after the edge $(ij)$ is removed; no path joins two neighbours of $i$ without passing through $i$. Multiplying the resulting relations along the tree telescopes the partial partition functions and gives $Z=\prod_i z_i/\prod_{(ij)}z_{ij}$ (Section III.2, Eqs. (58)–(69)), from which the free energy takes the Bethe form (Eq. (70)). This is the standard exact inference theorem for a tree.

## Remarks

- The statement is about a finite pairwise graphical model whose factor graph is a tree; it does not need the random graph ensembles of the cavity method. The condition is on the architecture of the interactions.
- The result says nothing about a graph with loops. The source notes that the same algorithm is well defined on any graph and is then called loopy belief propagation, but it is not assured to give exact results or to converge (Section III.2).
