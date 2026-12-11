---
type: result
summary: When the entropy-regularized interacting Wasserstein gradient flow of a two-player zero-sum game converges, its limit is the unique fixed point of the coupled Gibbs equations and, at low enough temperature, is an epsilon-Nash equilibrium.
rigor: proved
kind: theorem
provenance: published
source: "[[domingoenrich2020mean]]"
locator: "Theorem 1"
assumes: ["[[Two-player zero-sum game]]"]
about: ["[[Min-max optimization]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let a [[Two-player zero-sum game|two-player zero-sum game]] have value $F$ with strategies on compact Riemannian manifolds without boundary, and let $F$ be continuously differentiable and $L$-smooth in each argument. Let the two players be lifted to distributions over their strategies, and let the entropy-regularized interacting Wasserstein gradient flow run on the pair of distributions, each following the gradient flow of the expected value plus the entropy term of the other. Assume the flow starts from measures with densities and that $F$ is twice continuously differentiable. If the flow converges in time, its limit is the pair of distributions solving the coupled Gibbs equations

$$\mathrm{dnu}(u) = \tfrac{1}{\mathrm{nu}}\exp\left(-\beta \int F(u, v)\, \mathrm{d}\mathrm{muu}(v)\right), \qquad \mathrm{dnv}(v) = \tfrac{1}{\mathrm{nv}}\exp\left(\beta \int F(u, v)\, \mathrm{d}\mathrm{mvv}(u)\right),$$

where $\mathrm{muu}$ and $\mathrm{mvv}$ are the two players' distributions of which $\mathrm{dnu}$ and $\mathrm{dnv}$ are the densities, and $\beta$ is the inverse temperature of the noise; the pair solving them is unique. When $\beta$ is at least $\tfrac{4}{\varepsilon}\log\left(2 \tfrac{1 - V_\delta}{V_\delta}(2\,\mathrm{range}/\varepsilon - 1)\right)$, with $\mathrm{range}$ the length of the range of $F$, $\delta = \varepsilon / (2\operatorname{Lip}(F))$ and $V_\delta$ a lower bound on the volume of a ball of radius $\delta$, the limit is an $\varepsilon$-Nash equilibrium of the game.

> [!notation]
> - $\mathrm{dnu}$ — the density of the minimizing player's distribution over its strategies with respect to the measure of the strategy space.
> - $\mathrm{dnv}$ — the density of the maximizing player's distribution over its strategies with respect to the measure of the strategy space.
> - $\mathrm{muu}$, $\mathrm{mvv}$ — the two players' distributions over their strategies, of which $\mathrm{dnu}$ and $\mathrm{dnv}$ are the densities.
> - $\beta$ — the inverse temperature of the noise added to the gradient flow.
> - $\mathrm{range}$ — the length of the range of the value: its maximum minus its minimum. The source writes it `K_{\ell}`.
> - $V_\delta$ — a lower bound on the volume of a ball of radius $\delta$ in the strategy spaces.
> - $\mathrm{nu}$, $\mathrm{nv}$ — the normalizing constants of the two densities, written `$Z_x$` and `$Z_y$` in the source.
> - $\operatorname{Lip}$ — the Lipschitz constant of a function.
> - $\varepsilon$ — the accuracy of the Nash equilibrium: the error allowed in the equilibrium inequality.
> - $\delta$ — the radius at which the volume of a ball is bounded below, $\varepsilon$ over twice the Lipschitz constant of the value.

```quote
###### Theorem 1.

Suppose that 1 holds, that $\ell\in C^{2}(\mathcal{X}\times\mathcal{Y})$ and that the initial measures $\mu_{x,0},\mu_{y,0}$ have densities in $L^{1}(\mathcal{X}),L^{1}(\mathcal{Y})$. If a solution $(\mu_{x}(t),\mu_{y}(t))$ of the ERIWGF (7) converges in time, it must converge to the point $(\hat{\mu}_{x},\hat{\mu}_{y})$ which is the unique fixed point of the problem

$$\mathrm{dens}_{u}(u)=\frac{1}{\mathrm{nu}}e^{-\beta\int F(u,v)\ \mathrm{d}\mathrm{muu}(v)},\quad\mathrm{dens}_{v}(v)=\frac{1}{\mathrm{nv}}e^{\beta\int F(u,v)\ \mathrm{d}\mathrm{mvv}(u)}.$$

$(\hat{\mu}_{x},\hat{\mu}_{y})$ is an $\varepsilon$-Nash equilibrium of the game given by $\mathcal{L}$ when $\beta\geqslant\frac{4}{\varepsilon}\log\left(2\frac{1-V_{\delta}}{V_{\delta}}(2\,\mathrm{range}/\varepsilon-1)\right),$ where $\mathrm{range}:=\max F-\min F$ is the length of the range of $\ell$, $\delta:=\varepsilon/(2\operatorname{Lip}(F))$ and $V_{\delta}$ is a lower bound on the volume of a ball of radius $\delta$ in [...].
```

## Proof

In the source, Theorem 1, with its proof in Appendix C. The flow is the Kolmogorov forward equation of the Langevin descent-ascent dynamics of the players' particles; its stationary points solve the coupled Gibbs equations, and the source's bound on $\beta$ (in terms of the range of the value and the volume of a ball of radius $\delta$) is what makes the fixed point an $\varepsilon$-Nash equilibrium of the game given by $\mathcal{L}$ (Theorem 5 of the source's appendix).

## Remarks

- The source writes the strategies as `x`, `y`, their distributions as `\mu_x`, `\mu_y` and the value as `\ell`, and the two formulas above carry those names; this note renames them in the quote: $F$ for the value, because the wiki's $\ell$ is the loss on one example, $\mathrm{dnu}$ and $\mathrm{dnv}$ for the densities, because the GAN notes use a Greek letter for a density, $\mathrm{muu}$ and $\mathrm{mvv}$ for the two distributions over the strategies, and $\mathrm{nu}$, $\mathrm{nv}$, $\mathrm{range}$ for the normalizers and the range of the value.
- The theorem characterizes the stationary points of the flow; it does not prove that the flow converges in time, and the source says so. The temperature trades the accuracy of the equilibrium against the speed of convergence: the source notes that for non-convex potentials the convergence rate of the associated Fokker–Planck equation decreases exponentially with $\beta$, and that the entropic regularization biases the flow towards measures with full support, precluding convergence to sparse equilibria even when they exist.
- The statement is about the mean-field flow on distributions, not about gradient descent on the parameters of two networks. Its mixed Nash equilibrium is a pair of distributions over the strategies; a pure equilibrium, a pair of strategies, need not exist, as the source's Section 3 notes.