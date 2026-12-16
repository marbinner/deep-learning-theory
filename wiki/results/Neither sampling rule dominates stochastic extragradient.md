---
type: result
summary: On two two-dimensional stochastic monotone variational inequalities, same-sample and independent-sample stochastic extragradient swap stability, so neither sampling rule uniformly dominates the other.
rigor: empirical
provenance: published
source: "[[yoon2026same]]"
locator: "Section 1.1, Figure 1"
assumes: ["[[Same-sample stochastic extragradient]]", "[[Independent-sample stochastic extragradient]]", "[[The Figure 1 operators are linear stochastic operators with a monotone mean]]", "[[The Figure 1 experiment is two-dimensional and runs for 100 iterations]]", "[[The Figure 1 comparison uses a common square-root step size]]"]
unreported: [data, target, architecture, initialization]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

On the two two-dimensional stochastic monotone variational inequalities of Figure 1 of [[yoon2026same]], run [[Same-sample stochastic extragradient]] and [[Independent-sample stochastic extragradient]] with the same step size $\gamma_k=\hat\gamma_k=1/\sqrt{k+25}$ for $100$ iterations. On the instance with $(\rho,\nu)=(2,0)$ the same-sample dynamics is unstable while the independent-sample dynamics converges to the solution $(0,0)$; on the instance with $(\rho,\nu)=(0,2)$ the roles are reversed. Thus neither sampling rule uniformly dominates the other in this experiment.

```quote
Figure 1: Trajectories of S-SEG and I-SEG on two different two-dimensional stochastic monotone VIPs defined in Lemma 3.11: $J=\begin{bmatrix}0&-1\\
1&0\end{bmatrix}$, and $F(x;\xi_{1})=(\rho I+(1+\nu)J)x$ and $F(x;\xi_{2})=(-\rho I+(1-\nu)J)x$ for $x\in{\mathcal{X}}=\mathbb{R}^{2}$.
The two problems are constructed via different choices of $\rho$ and $\nu$, and both versions of SEG are run with step-size $\hat{\gamma}_{k}=\gamma_{k}=\frac{1}{\sqrt{k+25}}$ for $N=100$ iterations in both cases. In (a), S-SEG dynamics is unstable while I-SEG converges to the solution $(0,0)$, indicated with the “$\star$” marker, while in (b), the roles of S-SEG and I-SEG are reversed. Thus, neither sampling rule uniformly dominates the other.
```

> [!notation]
> - $\rho$, $\nu$ — parameters of the linear stochastic operator; the two instances are $(\rho,\nu)=(2,0)$ and $(0,2)$.
> - $\gamma$ — the common step size of the two variants.

## Method

The source runs both variants on the two linear stochastic operators defined in Lemma 3.11 with $(\rho,\nu)=(2,0)$ and $(0,2)$, using step size $1/\sqrt{k+25}$ for $100$ iterations and plotting the trajectories in Figure 1.

## Remarks

- The experiment is a finite-horizon numerical illustration; the source also proves separate divergence statements for each variant (Theorems 3.9 and 3.10 and Theorem 4.2), which are not claims about alternating gradient descent-ascent.
- The trajectories are for stochastic extragradient on variational inequalities over $\mathbb{R}^2$, so the result does not settle the question about alternating updates with same or independent minibatches.
