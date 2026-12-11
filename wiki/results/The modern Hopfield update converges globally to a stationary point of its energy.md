---
type: result
summary: The state of a modern Hopfield network under the update rule of Ramsauer et al. converges in energy to the energy of a stationary point of the energy, from every initialization; all its limit points are stationary points.
rigor: proved
kind: theorem
provenance: published
source: "[[ramsauer2020hopfield]]"
locator: "Theorems 1 and 2"
assumes: ["[[Modern Hopfield update]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Fixed point]]"]
models: ["[[Hopfield network]]"]
architectures: []
review: draft
---

Let a modern Hopfield network store patterns $x_1, \dots, x_N \in \mathbb{R}^d$ with inverse temperature $\beta > 0$, and update its state by the [[Modern Hopfield update]], $\xi^{t+1} = u(\xi^t) = X\,\mathrm{softmax}(\beta X^\top \xi^t)$, from any initialization $\xi^0$. Then the energy

$$E(\xi) = -\,\mathrm{lse}(\beta, X^\top \xi) + \tfrac{1}{2}\xi^\top \xi$$

converges: $E(\xi^t)$ tends to $E(\xi^\star)$ as $t \to \infty$ for a stationary point $\xi^\star$ of the energy, the update descends the energy at every step, and the distance between successive states tends to zero. Either the sequence $\xi^t$ converges to a stationary point, or its set of limit points is a connected and compact subset of the stationary points at the limit energy. The theorem does not assert that the state itself converges to a stationary point; when the set of stationary points at the limit energy is finite, it does (Theorem 2).

> [!notation]
> - $\xi^t$ — the state of the modern Hopfield network at update $t$: the state $\xi$ of [[Modern Hopfield update]] at step $t$, written with the subscript $t$ because the theorem is about the whole sequence of updates.

```quote
Theorem 1. The update rule Eq. (3) converges globally: For $\bm{\xi}^{t+1}=f(\bm{\xi}^{t})$, the energy $\mathrm{E}(\bm{\xi}^{t})\to\mathrm{E}(\bm{\xi}^{*})$ for $t\to\infty$ and a fixed point $\bm{\xi}^{*}$. [...] Theorem 2. For the iteration Eq. (3) we have $\mathrm{E}\left(\bm{\xi}^{t}\right)\to\mathrm{E}\left(\bm{\xi}^{*}\right)=\mathrm{E}^{*}$ as $t\to\infty$, for some stationary point $\bm{\xi}^{*}$. Furthermore, ${{\left\|\bm{\xi}^{t+1}-\bm{\xi}^{t}\right\|}}\to 0$ and either $\{\bm{\xi}^{t}\}_{t=0}^{\infty}$ converges or, in the other case, the set of limit points of $\{\bm{\xi}^{t}\}_{t=0}^{\infty}$ is a connected and compact subset of $\mathcal{L}\left(\mathrm{E}^{*}\right)$.
```

## Proof

The source proves Theorem 1 in Section 2 and in Appendix Theorem 1: the update is the concave-convex procedure for the energy, which is the sum of the convex $\frac{1}{2}\xi^\top\xi$ and the concave $-\mathrm{lse}$, so its energy decreases at every update, and the global convergence of the concave-convex procedure (Yuille & Rangarajan, 2002; Sriperumbudur & Lanckriet, 2009) gives the convergence of the energy. Theorem 2 is proved in the appendix by strengthening Zangwill's global convergence theorem for iterative algorithms.

## Remarks

- The convergence is in energy and to stationary points, not necessarily to a local minimum: the update can converge to a saddle point of the energy, and the source says so. [[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]] says when the stationary points near well separated patterns are the stored memories.
- The theorem holds for every initialization and every $\beta > 0$; it says nothing about how fast the energy descends, nor about which stationary point is reached.
- The theorem is about the continuous-state modern Hopfield network; the retrieval error of Theorems 4 and 5 adds the pattern-separation conditions.
- The source writes the state as `\bm{\xi}` and the update map as `f`; this wiki writes them $\xi$ and $u$, as in [[Modern Hopfield update]]. The energy here keeps no additive constants; the source's keeps $\beta^{-1}\log N$ and $\frac{1}{2}M^2$, which do not change the update.