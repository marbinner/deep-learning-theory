---
type: definition
kind: object
aliases: [Patch model with shared patches]
summary: "A binary classification data model in which each of T patch positions is drawn from a class-specific set or from a set of patches shared by both classes."
axis: data
source: "[[zhang2026theoretical]]"
locator: "Section 6.2 and Appendix B.1"
review: draft
---

The **two-class patch model with shared patches** is a binary classification data model with $T$ patch positions. For class $C_i$, $i \in \{1,2\}$, and position $k$, the patch $x_k$ is sampled from a position-specific candidate set

$$P_{i,k} = E_{i,k} \cup V_k,$$

where $E_{i,k}$ contains $N_k$ patches specific to class $i$ and $V_k$ contains $M_k$ patches shared by the two classes. At the same position the class-specific sets are disjoint, $E_{1,k}\cap E_{2,k}=\emptyset$, and the two classes overlap only through $V_k$. If an image belongs to class $C_i$, its $k$-th patch is independently and uniformly sampled from $P_{i,k}$. The source sets $N_k = N$ and $M_k = M$ for every position, and writes the shared-patch ratio as $r = M/(N+M)$. During masked pretraining, a mask of ratio $\rho$ selects $\rho T$ positions for the masked view and leaves the remaining $(1-\rho)T$ positions visible.

```quote
Consider two classes, $C_{1}$ and $C_{2}$, and $K$ patch positions arranged on a two-dimensional grid. For each class $C_{i}$ and position $k$, define a local candidate set

$$P_{i,k}=E_{i,k}\cup O_{k},$$

where $E_{i,k}$ contains $N$ class-specific patches and $O_{k}$ contains $M$ patches shared by the two classes. At the same position, the class-specific sets are disjoint, i.e., $E_{1,k}\cap E_{2,k}=\emptyset$, and the two classes overlap only through $O_{k}$. The identities of these candidate patches may vary with $k$. If an image belongs to class $C_{i}$, then its $k$-th patch is independently and uniformly sampled from $P_{i,k}$.

To create a masked view from an image, $\rho K$ positions are randomly selected as the masked portion, while the remaining $(1-\rho)K$ positions form the unmasked view, where $\rho$ is the mask ratio.
```

> [!notation]
> - $T$ — the number of patch positions; the source writes `K`.
> - $C_i$ — the class label, with two classes.
> - $P$ — the candidate set at a position; $P_{i,k}$ is the set for class $i$ and position $k$.
> - $E_{i,k}$ — the set of class-specific patches at position $k$ for class $i$.
> - $N$ — the number of class-specific patches at each position; $N_k$ is this number at position $k$.
> - $V_k$ — the set of patches shared by both classes at position $k$; the source writes `O_k`.
> - $M$ — the number of shared patches at each position; $M_k$ is this number at position $k$.
> - $r$ — the shared-patch ratio $M/(N+M)$.
> - $\rho$ — the mask ratio: the fraction of patch positions masked.
> - $\zeta$ — the label error: the probability that the class of an unmasked view differs from the class of the original input; the source writes `\alpha`.

## Remarks
