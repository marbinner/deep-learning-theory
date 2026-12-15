---
type: definition
kind: quantity
summary: "The free energy computed from cavity messages as a sum of site terms minus edge terms, equal to minus the temperature times the log partition function on a tree."
source: "[[zdeborova2016statistical]]"
locator: "Section III.2, Eqs. (65)–(70)"
uses: ["[[Cavity message]]"]
about: ["[[Cavity method]]"]
review: draft
---

Consider a pairwise graphical model on a graph with [[Cavity message|cavity messages]] $\nu_{i\to j}$ and local and pairwise weights $\psi_i$ and $\psi_{ij}$. For each vertex $i$ let

$$z_i=\sum_{s_i}\psi_i(s_i)\prod_{j\in\partial i}\left(\sum_{s_j}\nu_{j\to i}(s_j)\psi_{ij}(s_i,s_j)\right),$$

and for each edge $(ij)$ let

$$z_{ij}=\sum_{s_i,s_j}\nu_{i\to j}(s_i)\nu_{j\to i}(s_j)\psi_{ij}(s_i,s_j).$$

At temperature $T$, the **Bethe free energy** is the quantity

$$F_{\mathrm{Bethe}}=\sum_i\bigl(-T\log z_i\bigr)-\sum_{(ij)\in E}\bigl(-T\log z_{ij}\bigr).$$

On a tree it equals $-T\log Z$, with $Z$ the partition function; on a graph with loops the same expression defines the Bethe approximation to the free energy.

```quote
We thus obtain the expression of the free energy in a
convenient form, that can be computed directly from the knowledge of the cavity
messages, often called the Bethe free energy

$$\begin{split}&fN=-T\log Z=\sum_{i}f_{i}-\sum_{(ij)}f_{ij}\ ,\\
&f_{i}=-T\log z_{i}\ ,~~~f_{ij}=-T\log z_{ij}\ ,\end{split}$$

(70)

where $f_{i}$ is a “site term” coming from the normalization of the marginal distribution of site $i$, and is related to the
change in $Z$ when the site $i$ (and the corresponding edges) is added
to the system. $f_{ij}$ is an “edge” term that can be interpreted as
the change in $Z$ when the edge $(ij)$ is added. This provides a
convenient interpretation of the Bethe free energy
eq. (70): it is the sum of the free energy $f_{i}$ for all
sites but, since we have counted each edge twice we correct this by
subtracting $f_{ij}$ (see for instance [212]).
```

> [!notation]
> - $T$ — the temperature, the reciprocal of the inverse temperature.
> - $z_i$ — the normalization constant at vertex $i$; $z_{ij}$ is the analogous normalization constant on edge $(ij)$.
> - $F_{\mathrm{Bethe}}$ — the Bethe free energy, the extensive free energy computed from cavity messages.

## Remarks

- The source writes the extensive free energy as `fN`: a free energy density $f$ times the number of sites. This note calls the whole expression $F_{\mathrm{Bethe}}$, because $f$ is reserved for the output of a model in this wiki and the source's `N` is not a wiki-wide size.
- The site and edge terms are related to the changes in the partition function when a site or an edge is added to the system (Section III.2); the source states separately that the Bethe free energy does not have to be larger than the true free energy, so belief propagation is not a variational method (Section I.3.3).
- The source calls the expression (70) the Bethe free energy; it is exact on a tree, as [[Belief propagation is exact on a tree]] states, and it is an approximation on graphs with loops.
