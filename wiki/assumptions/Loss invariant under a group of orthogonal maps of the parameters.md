---
type: assumption
summary: The training objective is unchanged by every element of a group of linear maps of the parameters that preserve lengths, such as exchanges of units or heads and changes of the weights that undo a relabelling of the data.
axis: objective
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Symmetries of the loss landscape]]", "[[Specialization of attention heads]]"]
implies: ["[[Loss invariant under a group action on the parameters]]"]
review: draft
---

There is a group $G$ of orthogonal linear maps $g:\mathbb{R}^p\to\mathbb{R}^p$ of the parameters with

$$\mathcal{L}(g\theta)=\mathcal{L}(\theta)\qquad\text{for every }\theta\in\mathbb{R}^p\text{ and every }g\in G .$$

The parameters that no element changes form a linear subspace $\mathcal{I}=\{\theta: g\theta=\theta\text{ for every }g\in G\}$, the **symmetric set**. $\Pi$ is the orthogonal projection onto $\mathcal{I}$, and $\theta^\perp=\theta-\Pi\theta$ is the part of $\theta$ **across** the set. Its length is the distance of $\theta$ from $\mathcal{I}$.

> [!notation]
> - $G$ — a group of orthogonal maps of the parameters that leave the training objective unchanged.
> - $g$ — an element of $G$.
> - $\mathcal{I}$ — the symmetric set: the parameters that no element of $G$ changes.
> - $\Pi$ — the orthogonal projection onto the symmetric set.

## Remarks

- **Symmetries of the network.** Exchanging two hidden units, or two attention heads of one layer, permutes the entries of $\theta$. The loss of every single example is then unchanged. The symmetric set is the set of weights with equal units or equal heads.
- **Symmetries of the data.** If the distribution of the data does not change when the tokens get other names, and each token has entries of its own in the weights, as with one-hot embeddings, permuting the weights in the same way changes the loss of a single example but not the population loss. The loss on a finite sample is in general not invariant. The symmetric set is then the set of weights that treat all tokens alike. [[Invariant manifold of inductive reasoning]] and [[Relabelling-symmetric weights of the search layer]] are sets of this kind.
- **In the literature.** The condition is the setting of Proposition 3 of [[arjevani2019principle]]. [[zhao2026architecture]] (Definition 2.5) call $G$ an orthogonal symmetry group if it leaves the output of the network unchanged at every input. Here only the training objective has to be unchanged.
- **What it leaves out.** Rescalings that make one layer larger and the next one smaller preserve the loss of a ReLU network and do not preserve lengths.
- The squared length of the parameters is unchanged by $G$. So if the condition holds without an $\ell_2$ penalty, it holds with one.
