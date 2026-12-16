---
type: result
summary: "For patterns with a block-structured Gram matrix, increasing inverse temperature localizes modern Hopfield fixed points first on blocks and then on single patterns when blocks are large, and in one transition when blocks are small."
rigor: heuristic
provenance: published
source: "[[schimmenti2026bifurcation]]"
locator: "Section II, Eq. (4), and Supplementary Section IV.B"
assumes: ["[[Block-structured pattern Gram matrix]]", "[[Continuous-time modern Hopfield dynamics]]"]
independent-of: [target, initialization, objective, regime]
models: ["[[Hopfield network]]"]
architectures: ["[[Energy-based models]]"]
review: draft
---

Consider a modern Hopfield network evolving under continuous-time modern Hopfield dynamics, with $P$ stored patterns of unit norm whose Gram matrix $G$ has $M$ equal blocks of size $s = P/M$ with intra-block inner product $\rho_1$ and inter-block inner product $\rho_0$, at inverse temperature $\beta$. The source's convex-dual minimization and numerical fixed-point analysis show that as $\beta$ increases, for large blocks (small $M/P$) the fixed points localize in two successive transitions—from a uniform weight over all patterns to weights concentrated on a single block, and then from a block to a single pattern—while for small blocks the second transition temperature can lie below the first and there is a single transition from the uniform state to states localized on single patterns. The source reports that the first transition is predicted by the instability of the uniform fixed point and that numerical fixed points of random block-Gram matrices show the same two regimes.

```quote
The first transition happens from a uniform $\mathbf{w}$ among the patterns to fixed points concentrated inside the single blocks. The second transition involves a further localization to fixed points concentrated in single patterns. Notably, for specific values of $M/K$ and $\alpha$, the second temperature is lower than the first one, meaning that there is a unique bifurcation from a uniform state to states localized on single patterns. [...] We observe two transitions for large block sizes (small $M/K)$, while at small block sizes the transition becomes unique.
```

## Derivation

The source recasts the fixed points of the modern Hopfield dynamics as maxima of a convex-dual functional over the pattern simplex, with a quadratic term from the Gram matrix $G$ and an entropy term of weight $1/\beta$ (Eq. (4) of the source). For a block-structured Gram matrix it writes the free energies of three candidate fixed points—the uniform state over all patterns, a state uniform inside one block, and a state localized on a single pattern—and determines the critical inverse temperatures where their support changes (Supplementary Section IV.B, Eq. (S48) and Eqs. (S49) to (S51) of the source). Comparing these free energies gives either two successive transitions or a single transition when the second critical temperature lies below the first. The source checks this picture by computing stable fixed points and pattern entropy numerically for random block-Gram matrices at different $\beta$ and ratios $M/P$ (Section II, Figure 1(b)), and relates the two regimes to spectral separation in $G$ (Section II of the source).

## Remarks

- The source's analysis of the block-structured ensemble is analytical at the level of the convex-dual free energy and numerical for random block-Gram matrices; it is a local and global fixed-point bifurcation analysis rather than a rigorous theorem for every finite realization.
- The source writes the block size as `\alpha` and the number of patterns as `K`; the symbols here are those of [[Block-structured pattern Gram matrix]].
- The localization of a fixed point on single patterns does not by itself establish which fixed point an initial state reaches when several are stable.
