---
type: assumption
axis: target
summary: "The target commutes with the translations of the grid: translating the input signal translates the output of the map by the same translation."
source: "[[yarotsky2022universal]]"
locator: "Eq. (3.13), Section 3.2"
review: draft
---

The target is a map from the signal $\Xi$ of [[Signal on a grid and its translation]] to a signal or to a single number, and it is **translation equivariant**: translating the input signal by an offset $\gamma$ translates the output of the map by the same offset,

$$\mathrm{target}(Q_\gamma \Xi) = Q_\gamma\, \mathrm{target}(\Xi)$$

for every offset $\gamma$ and every input signal $\Xi$. When the output is a single number the identity reads $\mathrm{target}(Q_\gamma \Xi) = \mathrm{target}(\Xi)$: the output does not depend on where the object in the signal sits.

```quote
Let us prove the $\mathbb{R}^{\nu}$–equivariance of $f$, i.e.

$$f(R_{\gamma}\mathbf{\Phi})=R_{\gamma}f(\mathbf{\Phi}).$$

(3.13)

Let $D_{M}=[-M,M]^{\nu}\subset\mathbb{R}^{\nu}$ with some $M>0$, and $P_{D_{M}}$ be the orthogonal projector in $U$ onto the subspace of signals supported on the set $D_{M}$.
```

> [!notation]
> - $\mathrm{target}$ — the target function: the map from a signal to its output.
> - $Q_\gamma$ — the translation of a signal by the offset $\gamma$: it reads the signal at the positions shifted back by $\gamma$.
> - $\gamma$ — the displacement of one position of the grid from another: the shift of a layer's window.

## Remarks

- The condition is the case of [[Equivariant network (definition)]] for the group of translations, read on the target instead of on the network: the network that represents the target can only reproduce the target's symmetry if its own layers keep theirs.
- The condition restricts the class of targets that a translation-equivariant network can represent, and it is the hypothesis of [[A convnet without pooling approximates a map if and only if the map is translation equivariant]] in both directions. It says nothing about sample size, about fitting, or about training.
- A real-valued target that is translation equivariant is translation invariant. The source proves that pooling destroys the translation equivariance of the model in its continuum limit, and says that this is why it could not build an intrinsically invariant approximator for maps to $\mathbb{R}$ ([[yarotsky2022universal]], Section 5).
- The source writes the target as `$f$` and its input signal in bold `\mathbf{\Phi}`; this wiki reads the target as $\mathrm{target}$ and the signal as $\Xi$, since `d` and `f` are taken by the wiki's notation for the input dimension and for the model's output.