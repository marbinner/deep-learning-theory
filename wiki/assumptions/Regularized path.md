---
type: assumption
summary: "A regularized path of training. For a norm bound, the minimizer of the training loss within the region of parameters of norm at most that bound, and its evolution as the bound grows."
axis: algorithm
source: "[[tarzanagh2023transformers]]"
locator: "Section 2"
review: draft
---

Let the training loss be $\mathcal{L}(W)$ and let $\rho > 0$ be a norm bound. The [[Regularized path]] is the curve $\rho \mapsto \bar{W}_\rho$ in which $\bar{W}_\rho$ is the minimizer of $\mathcal{L}(W)$ over the parameters whose norm is at most $\rho$; the source calls these solutions (W-RP) and (KQ-RP) for the two parameterizations, and the ridge constraint "serves as an approximation for the number of iterations" of gradient descent. The implicit-bias results of the source state that the direction of this curve converges as the bound grows: $\lim_{\rho\to\infty} \bar{W}_\rho / \rho$ exists. The paper notes that the regularized path captures the global geometry of the problem and does not by itself describe gradient descent towards locally-optimal directions, which its Sections 4 and 5 treat separately.

> [!notation]
> - $\bar{W}_\rho$ — the minimizer of the training loss within the norm bound $\rho$, the point on the regularized path at bound $\rho$.
> - $\rho$ — the norm bound that defines the constrained region, which grows to infinity.

```quote
Given a parameter $R>0$, we consider an $\ell_{2}$-norm bound $R$, and define the regularized path solution associated with Objectives (W-ERM) and (KQ-ERM), respectively as (W-RP) and (KQ-RP). These update rules allow us to find the solution within a constrained region defined by the norm bound. The RP illustrates the evolution of ${\bm{\bar{W}}}_{R}$ as $R$ increases, capturing the essence of GD where the ridge constraint serves as an approximation for the number of iterations. [...] established a connection between the directional convergence of the RP (i.e., $\lim_{R\rightarrow\infty}{\bm{\bar{W}}}_{R}/R$) and GD.
```

## Remarks

- The condition restricts the algorithm only: it names the curve whose limit the result describes, not a property of the data or of the architecture.
- Results stated along the regularized path are statements about a limit of constrained minimizers; whether gradient descent itself follows that direction is a separate question, which the source answers for its setting in Sections 4 and 5.
- The source writes the norm bound as $R$; this note uses $\rho$ because $R$ is reserved for the risk in the wiki's notation.