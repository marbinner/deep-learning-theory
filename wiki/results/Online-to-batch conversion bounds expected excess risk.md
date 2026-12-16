---
type: result
summary: "For i.i.d. examples and convex losses, the weighted average of online iterates has expected population risk at most that of any fixed comparator plus the expected regret divided by the total weight."
rigor: proved
kind: theorem
provenance: published
source: "[[orabona2019online]]"
locator: "Theorem 3.1"
assumes: ["[[Closed convex feasible set]]", "[[Convex and subdifferentiable loss in the parameters]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [target, architecture, initialization, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]", "[[Population risk]]", "[[Excess risk]]"]
shows: []
quantity: ["[[Population risk]]", "[[Excess risk]]"]
about: ["[[Online learning and regret]]"]
review: draft
---

Let $\mathcal{C}$ be a nonempty closed convex feasible set ([[Closed convex feasible set]]), let $z_1, \dots, z_T$ be drawn independently from a data distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), and let $\ell(\theta; z)$ be convex and subdifferentiable in the parameters $\theta$ ([[Convex and subdifferentiable loss in the parameters]]). Fix positive deterministic weights $\alpha_1, \dots, \alpha_T$ and set the online loss at step $t$ to $\ell_t(\theta) = \alpha_t \ell(\theta; z_t)$. Run any online algorithm over the losses $\ell_1, \dots, \ell_T$, producing points $\theta_1, \dots, \theta_T$ in $\mathcal{C}$, and let

$$\bar{\theta} = \frac{1}{\sum_{t=1,\dots,T} \alpha_t} \sum_{t=1,\dots,T} \alpha_t \theta_t .$$

Then the expected [[Population risk|population risk]] of the weighted average obeys, for every fixed comparator $u \in \mathcal{C}$,

$$\mathbb{E}\bigl[R(\bar{\theta})\bigr] \le R(u) + \frac{\mathbb{E}\bigl[\mathcal{R}_T(u)\bigr]}{\sum_{t=1,\dots,T} \alpha_t} ,$$

where $R(\theta) = \mathbb{E}_{z \sim \mathcal{D}}[\ell(\theta; z)]$ is the expected loss and $\mathcal{R}_T(u) = \sum_{t=1,\dots,T} \bigl(\ell_t(\theta_t) - \ell_t(u)\bigr)$ is the [[Regret of an online optimizer|regret]] against $u$ on the weighted sequence. If $u$ minimizes $R$ over $\mathcal{C}$, the right side bounds the expected [[Excess risk|excess risk]] of $\bar{\theta}$.

```quote
Let $\mathcal{V}$ be a non-empty closed convex set of $\mathbb{R}^{d}$, $F(\boldsymbol{x})=\mathbb{E}[f(\boldsymbol{x},\boldsymbol{\xi})]$ where the expectation is w.r.t. $\boldsymbol{\xi}$ drawn from a distribution $\rho$ over some vector space $\mathcal{X}$, and $f:\mathcal{V}\times\mathcal{X}\rightarrow\mathbb{R}$ is convex and subdifferentiable in the first argument in $\mathcal{V}$. Draw $T$ samples $\boldsymbol{\xi}_{1},\dots,\boldsymbol{\xi}_{T}$ i.i.d. from $\rho$ and construct the sequence of losses $\ell_{t}(\boldsymbol{x})=\alpha_{t}f(\boldsymbol{x},\boldsymbol{\xi}_{t})$, where $\alpha_{t}>0$ are deterministic. Run any OCO algorithm over the losses $\ell_{t}$, to construct the sequence of predictions $\boldsymbol{x}_{1},\dots,\boldsymbol{x}_{T+1}$.
Then, we have

$$\mathbb{E}\left[F\left(\frac{1}{\sum_{t=1}^{T}\alpha_{t}}\sum_{t=1}^{T}\alpha_{t}\boldsymbol{x}_{t}\right)\right]\leq F(\boldsymbol{u})+\frac{\mathbb{E}[\operatorname{Regret}_{T}(\boldsymbol{u})]}{\sum_{t=1}^{T}\alpha_{t}},\ \forall\boldsymbol{u}\in\mathcal{V},$$

where the expectation is with respect to $\boldsymbol{\xi}_{1},\dots,\boldsymbol{\xi}_{T}$.
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $z_t$ — the observation drawn at step $t$ from the data distribution $\mathcal{D}$; the source writes it `\boldsymbol{\xi}_t`.
> - $\alpha_t$ — the deterministic positive weight of step $t$.
> - $\bar{\theta}$ — the weighted average of the online points $\theta_1, \dots, \theta_T$.
> - $u$ — the fixed comparator point in the feasible set.
> - $T$ — the number of steps of the run.

## Proof

The source proves the theorem in Section 3.1. The online point $\theta_t$ depends only on the observations before step $t$, so the law of total expectation gives $\mathbb{E}\sum_t \alpha_t R(\theta_t) = \mathbb{E}\sum_t \ell_t(\theta_t)$. Since the expected loss $R$ is convex, Jensen's inequality bounds $R(\bar{\theta})$ by the weighted average of the $R(\theta_t)$, and subtracting the comparator's loss turns the right side into the expected regret divided by $\sum_t \alpha_t$.

## Remarks

- The bound is in expectation over the draw of the data; [[Online-to-batch conversion bounds excess risk with high probability]] gives a high-probability version under a bounded loss in $[0, 1]$.
- The average is weighted by the deterministic $\alpha_t$, so different steps can be given different importance; taking all $\alpha_t = 1$ gives the ordinary average of the iterates and divides the expected regret by $T$.
- The source states the result for any OCO algorithm and writes it for all comparators $u \in \mathcal{C}$; it does not require the algorithm to be one of the algorithms analysed in the source.
- The source writes the feasible set as `V`, the observation as `\boldsymbol{\xi}_t` and the expected loss as `F`; this note writes $\mathcal{C}$, $z_t$ and $R$, following the wiki's notation for parameters and population risk.
