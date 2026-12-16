---
type: assumption
summary: The Figure 1 experiments use the two linear stochastic operators of Lemma 3.11 with a monotone mean, two parameter choices and uniform sampling of the two indices.
axis: objective
source: "[[yoon2026same]]"
locator: "Section 1.1, Figure 1 and Lemma 3.11"
review: draft
---

In the comparison of Figure 1 of [[yoon2026same]], the objective operator is one of the two linear stochastic operators of Lemma 3.11 on $\mathbb{R}^2$, with the two parameter choices $(\rho,\nu)=(2,0)$ and $(0,2)$ and with the index sampled uniformly from $\{1,2\}$; the sampled operators are linear and their mean is monotone.

```quote
Figure 1: Trajectories of S-SEG and I-SEG on two different two-dimensional stochastic monotone VIPs defined in Lemma 3.11: $J=\begin{bmatrix}0&-1\\
1&0\end{bmatrix}$, and $F(x;\xi_{1})=(\rho I+(1+\nu)J)x$ and $F(x;\xi_{2})=(-\rho I+(1-\nu)J)x$ for $x\in{\mathcal{X}}=\mathbb{R}^{2}$.
The two problems are constructed via different choices of $\rho$ and $\nu$, and both versions of SEG are run with step-size $\hat{\gamma}_{k}=\gamma_{k}=\frac{1}{\sqrt{k+25}}$ for $N=100$ iterations in both cases. In (a), S-SEG dynamics is unstable while I-SEG converges to the solution $(0,0)$, indicated with the “$\star$” marker, while in (b), the roles of S-SEG and I-SEG are reversed. Thus, neither sampling rule uniformly dominates the other.
[...]

#### 3.11 .

Let $J=\begin{bmatrix}0&-1\\
1&0\end{bmatrix}$, and let $F(x;\xi_{1})=(\rho I+(1+\nu)J)x$ and $F(x;\xi_{2})=(-\rho I+(1-\nu)J)x$ for $x\in{\mathcal{X}}=\mathbb{R}^{2}$, where $\rho,\nu\in\mathbb{R}$ are fixed.
Then the stochastic VIP with $F(x)=\frac{1}{2}\left(F(x;\xi_{1})+F(x;\xi_{2})\right)$ satisfies 2.1 and 2.3 with $L=\sqrt{\rho^{2}+(1+|\nu|)^{2}}$, has the mean operator $F(x)=Jx$ given that $i\in\{1,2\}$ is sampled uniformly, and has a unique solution $x_{\star}=0$.
```

> [!notation]
> - $\rho$, $\nu$ — the two parameters of the linear stochastic operator in Lemma 3.11; the two instances are $(\rho,\nu)=(2,0)$ and $(0,2)$.
