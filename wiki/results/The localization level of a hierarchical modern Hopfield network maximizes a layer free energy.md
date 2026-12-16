---
type: result
summary: "In the infinite-level limit of hierarchical patterns, the level on which modern Hopfield fixed points localize maximizes a layer free energy, and the selection is continuous or discontinuous according to an overlap integral."
rigor: heuristic
provenance: published
source: "[[schimmenti2026bifurcation]]"
locator: "Section II, Eq. (15), and Supplementary Section V, Eqs. (S61) to (S63)"
assumes: ["[[Infinitely hierarchical patterns]]", "[[Infinite hierarchical continuum limit]]", "[[Continuous-time modern Hopfield dynamics]]"]
independent-of: [target, initialization, objective]
models: ["[[Hopfield network]]"]
architectures: ["[[Energy-based models]]"]
review: draft
---

Consider a modern Hopfield network evolving under continuous-time modern Hopfield dynamics whose patterns have an infinitely hierarchical Gram matrix in the infinite hierarchical continuum limit, with block size $s(u)$ and intra-block overlap $q(u)$ smooth functions of the continuous level $u \in [0, 1]$, at inverse temperature $\beta$. The source derives a layer free energy $\Phi(u)$ for a fixed point uniformly localized on a block at level $u$ and shows that the selected level maximizes $\Phi(u)$ over $u$. Under the assumptions that the block size decreases with the level, $s'(u) < 0$, and the overlap increases, $q'(u) > 0$, if a certain overlap integral decreases with $u$, then the selected level moves continuously as $\beta$ increases; if this condition fails, the selected level changes discontinuously between separated levels, and the maximizing level is determined by comparing their free energies.

> [!notation]
> - $\Phi(u)$ — the layer free energy for a fixed point uniformly localized on a block at level $u$. The source writes it `\mathcal{F}(s)`.

```quote
In this limit, the selected layer over which sites localize at a value of $\beta$ is given by the maximization of the layer free energy:

$$\mathcal{F}(s)=\beta^{-1}\log{N(s)}+\frac{1}{2}\left[q(s)+\int_{s}^{1}\frac{N(u)}{N(s)}q^{\prime}(u)du\right].$$

(15)

[...]
Under the assumption that $N(s)^{\prime}<0$ (decreasing block size in the hierarchy) and $q(s)^{\prime}>0$ (increasing correlation for higher layers), if $I(s)^{\prime}<0~\forall~s$ then Eq. (16) has a unique solution $s^{*}$ for fixed $\beta$, and $\frac{ds^{*}}{d\beta}>0$, meaning that as $\beta$ increases higher layers are selected continuously. [...] If this is not satisfied, the selected layer changes discontinuously, analogously to what is obtained from a Maxwell construction.
```

## Derivation

The source derives the convex-dual functional of a modern Hopfield network over the pattern simplex and evaluates it on a fixed point that is uniform on a block at level $u$ of the hierarchy (Supplementary Section V.A of the source). For a finite hierarchy with block size $s_h$ and overlap $q_h$ at level $h$, the value of the dual objective at level $h$ is a layer free energy made of the entropy term $\beta^{-1}\log s_h$ plus half the average overlap inside the block at level $h$, and the selected level is the one maximizing it (Eq. (S61) of the source). Taking the continuum limit gives the layer free energy of Eq. (15) of the source. Differentiating with respect to the level produces a condition whose sign depends on an overlap integral; when that integral decreases monotonically with the level the maximizing level moves continuously as $\beta$ increases, and otherwise the maximizer jumps discontinuously as in a Maxwell construction (Section II and Supplementary Section V.B of the source).

## Remarks

- The layer free energy and its maximization are derived from the convex-dual formulation of the modern Hopfield network for an infinite hierarchy; the criterion for continuous versus discontinuous selection is obtained under the stated monotonicity assumptions on the block size and overlap profiles.
- The source writes the level variable as `s` and the number of levels as `L`; here the level variable is $u$ and the general notation follows [[Infinitely hierarchical patterns]].
- This result describes which localization level is selected at a given inverse temperature; it does not by itself determine the basin of attraction of each localized fixed point.
