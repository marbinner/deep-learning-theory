---
type: result
summary: In the worst case over convex objectives, local SGD on machines whose local gradients disagree has a suboptimality that grows with that disagreement, and no number of local steps removes it.
rigor: proved
kind: theorem
provenance: published
source: "[[woodworth2020minibatch]]"
locator: "Theorem 2, convex case"
review: draft
assumes: ["[[Local SGD (definition)]]", "[[Convex local objectives]]", "[[Lipschitz gradient of the loss on every example]]", "[[Bounded variance of the stochastic gradient]]", "[[Bounded gradient dissimilarity at the optimum]]", "[[Zero initialization]]"]
independent-of: [target, architecture, regime]
quantity: "[[Suboptimality of an iterate]]"
about: "[[Local SGD and federated averaging]]"
---

Let $J$ machines each hold their own data distribution, with local objectives $\mathcal{L}_m$ whose average is $\mathcal{L}$, and let each local objective be convex with a gradient that is $\Lambda$-Lipschitz. Let every machine's stochastic gradient have variance at most $\nu^2$, let $\zeta_\star$ bound the disagreement of the local gradients at a global minimizer, and let $B_\star$ bound the distance from the initialization to a minimizer. Run [[Local SGD (definition)|local SGD]] with $J$ workers for $T$ steps per worker, split into $Q$ rounds of $h = T/Q$ local steps, at any fixed learning rate $\eta$. Then there are objectives in four dimensions meeting these conditions for which the averaged iterate $\hat\theta$ has

$$
\mathbb{E}\, \mathcal{L}(\hat\theta) - \mathcal{L}^\star
\ge C_{\mathrm{lb}} \left( \min\left\{ \frac{\Lambda B_\star^2}{Q}, \, \frac{\left(\Lambda \zeta_\star^2 B_\star^4\right)^{1/3}}{Q^{2/3}} \right\}
+ \frac{\left(\Lambda \nu^2 B_\star^4\right)^{1/3}}{T^{2/3}}
+ \frac{\nu B_\star}{\sqrt{J T}} \right)
$$

for a universal constant $C_{\mathrm{lb}}$. The bound grows with $\zeta_\star$ and does not fall with the number of local steps $h$, whereas the bound for minibatch SGD in the same setting contains no $\zeta_\star$; the source concludes that for sufficiently heterogeneous objectives local SGD is strictly worse than minibatch SGD, whatever the frequency of communication.

```quote
For any $M$, $K$, and $R$ there exist objectives in four dimensions such that Local SGD initialized at zero and using any fixed stepsize $\eta$ will have suboptimality at least

$\displaystyle\mathbb{E}F(\hat{x})-F^{*}$
$\displaystyle\geq c\cdot\left(\min\left\{\frac{HB^{2}}{R},\,\frac{\left(H\zeta_{*}^{2}B^{4}\right)^{1/3}}{R^{2/3}}\right\}+\frac{\left(H\sigma^{2}B^{4}\right)^{1/3}}{K^{2/3}R^{2/3}}+\frac{\sigma B}{\sqrt{MKR}}\right)$
$\displaystyle\geq c\cdot\left(\min\left\{\Delta\exp\left(-\frac{6\lambda R}{H}\right),\,\frac{H\zeta_{*}^{2}}{\lambda^{2}R^{2}}\right\}+\min\left\{\Delta,\,\frac{H\sigma^{2}}{\lambda^{2}K^{2}R^{2}}\right\}+\frac{\sigma^{2}}{\lambda MKR}\right)$

under the convex and strongly convex assumptions (for $H\geq 16\lambda$), respectively. [...] for $\zeta_{*}^{2}\geq 1/R\Rightarrow(\zeta_{*}/R)^{2/3}\geq 1/R$, the lower bound shows that Local SGD has error at least $1/R+1/\sqrt{MKR}$ and thus performs strictly worse than Minibatch, regardless of $K$.
```

> [!notation]
> - $Q$ — the number of communication rounds of the run.
> - $B_\star$ — the distance from the initialization to a minimizer of the objective.
> - $C_{\mathrm{lb}}$ — a universal constant of the lower bound, whose value the source does not give.

## Proof

In the source, by a construction: four-dimensional convex objectives whose local objectives share a minimizer in the homogeneous part but whose local gradients at the optimum differ by $\zeta_\star$, chosen so that each local step moves away from the global minimizer by an amount that the averaging cannot undo. The bound is then read off from that construction.

## Remarks

- The source writes the objective as `F`, its minimum as `F^*`, the parameters as `x`, the smoothness constant as `H`, the number of machines as `M`, the local steps per round as `K`, the rounds as `R`, the variance as `\sigma^2`, the bound on the minimizer as `B` and the heterogeneity as `\zeta_*`. This wiki writes $\mathcal{L}$, $\mathcal{L}^\star$, $\theta$, $\Lambda$, $J$, $h$, $Q$, $\nu^2$, $B_\star$ and $\zeta_\star$: $H$ is the Hessian, $M$ and $B$ are a width and a batch size in other pages, $K$ is a kernel, $R$ is the risk, and the wiki's $\sigma$ is the standard deviation of the label noise.
- The statement is the convex case of the source's Theorem 2; the theorem also gives a bound under strong convexity, which is not reproduced here.
- The bound is a worst case over objectives: it says that some objectives meeting the conditions make local SGD slow, not that every heterogeneous problem does. The source reports an experiment on binary logistic regression on MNIST in which local SGD is worse than minibatch SGD unless the disagreement is very small and the number of local steps large.
