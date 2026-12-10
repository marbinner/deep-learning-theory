---
type: definition
summary: The smallest number of new latent coordinates that any ordering of the target's non-zero basis elements adds at once.
kind: quantity
source: "[[abbe2023leap]]"
locator: "Definition 1"
review: draft
---

The target $f^\star$ depends on the input through latent coordinates, and its non-zero Hermite (for Gaussian inputs) or Fourier--Walsh (for Boolean inputs) basis elements have supports $J_1, \dots, J_{\lvert\mathcal{J}\rvert}$, vectors of non-negative integer exponents indexed by the latent coordinates. Its **leap complexity** is

$$\mathrm{Leap}(f^\star) := \min \max_{i} \Bigl\lVert J_i \setminus \bigcup_{j < i} J_j \Bigr\rVert_1,$$

where the minimum is over the orderings $J_1, \dots, J_{\lvert\mathcal{J}\rvert}$ of $\mathcal{J}$ and the norm adds, over the latent coordinates, the exponent that $J_i$ gives a coordinate that no earlier $J_j$ gives a positive exponent: in the Gaussian case a new coordinate counts with its multiplicity, and in the Boolean case the norm is the number of new coordinates. A target is a **leap-$k$ function** when its leap complexity is $k$. A leap-$1$ Boolean target is one whose supports form a [[Sparse Boolean target with a merged staircase|merged staircase]].

```quote
Let $h_{*}$ be as before with non-zero basis elements given by the subset ${\mathcal{S}}(h_{*}):=\{S_{1},\ldots,S_{m}\}$, $m\in\mathbb{Z}_{+}$. We define the leap complexity of $h_{*}$ [...] We then say that $h_{*}$ is a leap-$\mathrm{Leap}(h_{*})$ function.
```

> [!notation]
> - $\mathrm{Leap}(f^\star)$ — the leap complexity of the target.
> - $\mathcal{J}$ — the set of supports of the non-zero Hermite or Fourier--Walsh basis elements of the target.
> - $J_i$ — one support in $\mathcal{J}$, a vector of non-negative integer exponents indexed by the latent coordinates; $J_1, \dots, J_{\lvert\mathcal{J}\rvert}$ is an ordering of $\mathcal{J}$.

## Remarks

- The definition reads the target in the orthogonal basis of its latent coordinates: the Hermite basis for Gaussian inputs and the Fourier--Walsh basis for Boolean inputs. The leap is a property of that expansion and of the ordering of its terms, not of the ambient dimension.
- Leap $1$ is the merged staircase of [[abbe2022merged]]: each monomial adds at most one new variable. A parity $z_1 z_2 \cdots z_P$ is leap $P$, because its single monomial adds all $P$ coordinates at once, while a vanilla staircase $z_1 + z_1 z_2 + \dots + z_1 \cdots z_P$ is leap $1$.
- The source writes the target as `h_*`, its Fourier or Hermite support as `S(h_*)`, and the supports as `S_1, ..., S_m`; this note writes the target as the wiki's $f^\star$ and its supports as $J_1, \dots, J_{\lvert\mathcal{J}\rvert}$, because $S$ is the training sample and $m$ the width in this wiki.
- [[abbe2023leap]] puts the leap forward as the quantity that governs the time complexity of online SGD on a regular network: it conjectures that learning a target to any accuracy takes $\tilde\Theta(d^{\max(\mathrm{Leap}(f^\star), 2)})$ total time, and proves a version for two-layer networks on Gaussian inputs (Conjecture 1).
