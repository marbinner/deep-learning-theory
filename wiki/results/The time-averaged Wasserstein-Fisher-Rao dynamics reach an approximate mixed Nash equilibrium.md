---
type: result
summary: The time-averaged measures of the Wasserstein-Fisher-Rao dynamics of a two-player zero-sum game reach a Nikaido-Isoda error at most epsilon at the time (alpha gamma)^(-1/2) when the position-to-weight step-size ratio is small enough.
rigor: proved
kind: theorem
provenance: published
source: "[[domingoenrich2020mean]]"
locator: "Theorem 2"
assumes: ["[[Two-player zero-sum game]]"]
about: ["[[Min-max optimization]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let a [[Two-player zero-sum game|two-player zero-sum game]] have value $F$ with strategies on compact Riemannian manifolds without boundary, and let the two players be lifted to distributions over their strategies that run under the Wasserstein-Fisher-Rao flow, a dynamics that moves the measures both by transport and by changing their weights, with a position step size $\gamma$ and a weight step size $\alpha$. Let the two initial measures have Radon-Nikodym derivatives with respect to the measure of the strategy spaces that are bounded below by positive constants, on which the constant of the theorem below depends. Then for any $\varepsilon > 0$ and any $\varrho$ in $(0, 1/2)$ there is a constant depending on the dimensions, the curvatures and those lower bounds such that, when $\gamma/\alpha < 1$ and $\gamma/\alpha$ is at most $(\varepsilon/C)^{2/(1-\varrho)}$, the time-averaged measures of the flow at the time $t_0 = (\alpha\gamma)^{-1/2}$ have a Nikaido-Isoda error at most $\varepsilon$.

> [!notation]
> - $\gamma$ — the step size of the position of the Wasserstein-Fisher-Rao flow.
> - $\alpha$ — the step size of the weight of the flow.
> - $C$ — the constant of the theorem: it depends on the dimensions of the strategy spaces, their curvatures and the lower bounds on the initial densities.
> - $t_0$ — the time at which the bound holds, $(\alpha\gamma)^{-1/2}$.
> - $\mathrm{NI}$ — the Nikaido-Isoda error of a pair of distributions: the largest gain either player could get by moving alone, in expectation.
> - $\varepsilon$ — the accuracy of the Nash equilibrium: the error allowed in the equilibrium inequality.
> - $\varrho$ — a free parameter of the bound, in $(0, 1/2)$. The source writes it `\delta`.

```quote
###### Theorem 2.

Let $\varepsilon>0$ arbitrary. Suppose that $\nu_{x,0},\nu_{y,0}$ are such that their Radon-Nikodym derivatives with respect to the Borel measures of $\mathcal{X},\mathcal{Y}$ are lower-bounded by $e^{-K^{\prime}_{x}},e^{-K^{\prime}_{y}}$ respectively. For any $\delta\in(0,1/2)$, there exists a constant $C_{\delta,\mathcal{X},\mathcal{Y},K^{\prime}_{x},K^{\prime}_{y}}>0$ depending on the dimensions of $\mathcal{X},\mathcal{Y}$, their curvatures and $K^{\prime}_{x},K^{\prime}_{y}$, such that if $\gamma/\alpha<1$, $\frac{\gamma}{\alpha}\le\left(\varepsilon/C_{\delta,\mathcal{X},\mathcal{Y},K^{\prime}_{x},K^{\prime}_{y}}\right)^{\frac{2}{1-\delta}}$

$$\text{NI}(\bar{\nu}_{x}(t_{0}),\bar{\nu}_{y}(t_{0}))\le\varepsilon\quad\text{where}\quad t_{0}=(\alpha\gamma)^{-1/2}.$$ (10)
```

## Proof

In the source, Theorem 2, with its proof in Appendix D, which builds on the convergence properties of continuous-time mirror descent and follows the proof of Theorem 3.8 of Chizat (2019), as the source says.

## Remarks

- The source writes the two measures as `\nu_x`, `\nu_y`, their time averages with a bar, the constant with the subscripts `\delta,\mathcal{X},\mathcal{Y},K^{\prime}_{x},K^{\prime}_{y}`, and the error as `\text{NI}`; this note writes $C$, $t_0$ and $\mathrm{NI}$ for them, and leaves the two measures as the flow's pair. The source's bound on the constant is the condition $\gamma/\alpha \le (\varepsilon/C)^{2/(1-\varrho)}$ above.
- The guarantee is on a time average at a finite horizon, not on the measures themselves, and the source says so: "This result is not a convergence result for the measures, but rather on the value of the NI error. Notice that it involves time-averaging and a finite horizon." The error $\varepsilon$ is made small by making $\gamma/\alpha$ small, which the source notes makes mirror descent the main driver of the dynamics, while its experiments prefer much larger ratios; a satisfying explanation of the gap is, in the source's words, still sought after.
- The statement is about the lifted flow on distributions, not about gradient descent on the parameters of two networks, and the equilibrium it reaches is mixed: a pair of distributions over the strategies.