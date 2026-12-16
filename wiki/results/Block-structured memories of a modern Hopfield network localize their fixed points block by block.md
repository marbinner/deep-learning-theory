---
type: result
summary: "A modern Hopfield network with block-correlated memories shows two bifurcations as the inverse temperature grows: fixed points concentrate inside blocks, then localize on single patterns, merging into one transition for small blocks."
rigor: heuristic
provenance: published
source: "[[schimmenti2026bifurcation]]"
locator: "Section II and Supplementary Materials B"
assumes: ["[[Patterns in blocks of equal overlap]]", "[[Modern Hopfield update]]"]
independent-of: [target, architecture, initialization, objective]
models: ["[[Modern Hopfield networks]]"]
review: draft
---

Consider a [[Modern Hopfield networks|modern Hopfield network]] with [[Modern Hopfield update]] whose stored patterns satisfy [[Patterns in blocks of equal overlap]]: $M_{\mathrm{blk}}$ equal blocks of $\alpha$ patterns, intra-block correlation $\rho_{1}$ and inter-block correlation $\rho_{0}$, with $K = \alpha M_{\mathrm{blk}}$ patterns in total. As the inverse temperature $\beta$ grows from zero, the fixed points of the convex-dual functional change support in two stages. The first transition takes the uniform fixed point — equal weight $1/K$ on every pattern — to fixed points concentrated inside single blocks; the second localizes them on single patterns. For specific values of the block ratio $M_{\mathrm{blk}}/K$ and of $\alpha$ the second temperature is lower than the first one, and the transition from the uniform state to states localized on single patterns is unique. The source identifies the critical $\beta$ values of the two transitions from the free energies of its Supplementary Materials B at finite $K=\alpha M$ patterns, with the inverse temperature growing from zero, and verifies the transitions numerically for random block Gram matrices. The result is about where the fixed points localize; it does not give a number of stored patterns at which individual patterns become reliably retrievable.

```quote
The first transition happens from a uniform $\mathbf{w}$ among the patterns to fixed points concentrated inside the single blocks. The second transition involves a further localization to fixed points concentrated in single patterns. Notably, for specific values of $M/K$ and $\alpha$, the second temperature is lower than the first one, meaning that there is a unique bifurcation from a uniform state to states localized on single patterns. To verify the validity of these arguments in a real-case scenario, we analyze the transitions in stable fixed points for random block-Gram matrices [...] We obtained the stable fixed points numerically for different values of $\beta$ and $M/K$ (Fig. 1(b)), where we show the entropy of the patterns for different $\beta$ values and different numbers of blocks. We observe two transitions for large block sizes (small $M/K)$, while at small block sizes the transition becomes unique.
```

## Remarks

- The source states this result for the deterministic dynamics and its convex-dual formulation, as a statement about the organization of the equilibria; the free energies of the three states come from the symmetry of the block ensemble (Supplementary Materials B of the source).
- The source states the first-transition criterion as reproducing the observed first transition well; for the second it verifies the transitions numerically for random block Gram matrices without claiming its criterion locates the second exactly ([[schimmenti2026bifurcation]], Section II).
- For i.i.d. patterns the same analysis gives a single transition from the uniform state to single-pattern localization (Eq. (14) of the source), so the two-stage picture is a consequence of the block structure of the correlations.
- The same model in the continuum limit of hierarchical blocks: the selected layer changes continuously when the level energy is concave in the block entropy, and discontinuously otherwise (Section II of the source).
- The source writes the number of patterns as `K` and the number of blocks as `M`, and the simplex weights as `\mathbf{w}`; this wiki writes the number of blocks as $M_{\mathrm{blk}}$, because `K` is a kernel and `M` a norm scale or a bias throughout the wiki, and it does not name the weights with `w`, which is reserved for a weight vector.