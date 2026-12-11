---
type: result
summary: The Kullback-Leibler divergence from a model to a nearby model is one half of the squared distance in the Fisher information metric, to second order in the change of the parameters.
rigor: proved
kind: proposition
provenance: published
source: "[[martens2020natural]]"
locator: "Section 6"
quantity: "[[Fisher information matrix]]"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $\rho_\theta$ be the density that a parametric model with parameters $\theta \in \mathbb{R}^p$ assigns to an example, and let $F(\theta)$ be the [[Fisher information matrix]] of the model at $\theta$. For a change $\delta$ of the parameters, as $\delta \to 0$,

$$\operatorname{KL}(\rho_{\theta+\delta} \Vert \rho_\theta) = \frac{1}{2}\,\delta^\top F(\theta)\,\delta + O\bigl(\lVert \delta \rVert^3\bigr) .$$

The Fisher information matrix is therefore the Hessian of the Kullback-Leibler divergence at $\delta = 0$, and it defines the local quadratic approximation of the divergence: a Riemannian metric on the model whose squared line element is $\delta^\top F(\theta)\,\delta$.

```quote
To formalize this, one can use the well-known connection between the KL divergence and the Fisher, given by the Taylor series approximation

$\displaystyle\KL(P_{x,y}(\theta+d)\|P_{x,y}(\theta))=\frac{1}{2}d^{\top}Fd+O(d^{3})$

where “$O(d^{3})$” is short-hand to mean terms that are order 3 or higher in the entries of $d$. Thus, $F$ defines the local quadratic approximation of this distance, and so gives the mechanism of local translation between the geometry of the space of distributions, and that of the original parameter space with its default Euclidean geometry.
```

> [!notation]
> - $\rho_\theta$ — the density that the model with parameters $\theta$ assigns to an example.
> - $\delta$ — a change of the parameters, a vector in $\mathbb{R}^p$.

## Proof

The source states the expansion as the well-known connection between the divergence and the Fisher (Section 6). It follows by expanding $\log \rho_{\theta+\delta}$ to second order in $\delta$ and using that the score $\nabla_\theta \log \rho_\theta$ has mean zero under $\rho_\theta$, so that the first-order term of the divergence vanishes and its second-order term is $\frac{1}{2}\delta^\top F(\theta)\delta$.

## Remarks

- The source writes the model distribution as `P_{x,y}(\theta)` and the parameter change as `d`. This note writes the density as $\rho_\theta$ and the change as $\delta$, because $d$ is the input dimension and $p$ the number of parameters in this wiki.
- The divergence is not symmetric and is not a distance; its symmetric second-order part is the metric. The source says that the associated metric of the space of distributions is not the square root of the divergence but is locally equivalent to it (Section 6).
- The statement is local: it describes the divergence for an infinitesimal change of the parameters and says nothing about two distributions that are far apart.
