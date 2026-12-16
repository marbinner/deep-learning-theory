---
type: assumption
summary: The initial strategy pair of the game is not the equilibrium point of the game.
axis: initialization
source: "[[gidel2019variational]]"
locator: "Appendix B.1, proof of Proposition 1"
uses: ["[[Two-player zero-sum game]]"]
review: draft
---

For a [[Two-player zero-sum game]] with equilibrium pair $(u^\star,v^\star)$, the initial pair satisfies $(u_0,v_0)\ne(u^\star,v^\star)$. In the bilinear example of the source, where the equilibrium is the origin, this says that the initial squared distance from the origin is positive; an initialization at the equilibrium stays there trivially and is excluded from the nonconvergence statement.

```quote
Hence, if $\theta_{0}^{2}+\phi_{0}^{2}>0$, the sequence $(\theta_{t},\phi_{t})$ is bounded but do not converge to 0. Moreover the update rule gives us,
```

> [!notation]
> - $u_0$, $v_0$ — the initial strategy vectors; the source writes the source symbols in the bilinear example.
> - $u^\star$, $v^\star$ — the equilibrium strategy vectors.

## Remarks

- The same condition appears as a non-equilibrium start in the divergence theorem of [[chavdarova2019reducing]] and in the counterexamples of [[yoon2026same]].
- The condition says only that the initialization is not the equilibrium; it puts no bound on how far away it is.
