---
type: assumption
summary: Both sampling variants in the Figure 1 comparison use the symmetric step size one over the square root of the iteration count plus 25.
axis: algorithm
source: "[[yoon2026same]]"
locator: "Section 1.1, Figure 1"
review: draft
---

Both variants use the symmetric step size $\gamma_k=1/\sqrt{k+25}$ at step $k$, where the extrapolation step size equals the update step size.

```quote
Figure 1: Trajectories of S-SEG and I-SEG on two different two-dimensional stochastic monotone VIPs defined in Lemma 3.11: $J=\begin{bmatrix}0&-1\\
1&0\end{bmatrix}$, and $F(x;\xi_{1})=(\rho I+(1+\nu)J)x$ and $F(x;\xi_{2})=(-\rho I+(1-\nu)J)x$ for $x\in{\mathcal{X}}=\mathbb{R}^{2}$.
The two problems are constructed via different choices of $\rho$ and $\nu$, and both versions of SEG are run with step-size $\hat{\gamma}_{k}=\gamma_{k}=\frac{1}{\sqrt{k+25}}$ for $N=100$ iterations in both cases. In (a), S-SEG dynamics is unstable while I-SEG converges to the solution $(0,0)$, indicated with the “$\star$” marker, while in (b), the roles of S-SEG and I-SEG are reversed. Thus, neither sampling rule uniformly dominates the other.
```

> [!notation]
> - $\gamma_k$ — the common update step size at step $k$, equal to the extrapolation step size.
