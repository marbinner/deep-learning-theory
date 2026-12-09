---
type: assumption
summary: The fixed first-layer weights of a random features model are independent draws from the uniform distribution on the sphere of radius root d.
axis: initialization
source: "[[mei2022generalization]]"
locator: "Section 1 and Theorem 2"
review: draft
---

The first-layer weights $w_1, \dots, w_m$ of the [[Random features model (definition)|random features model]] are independent draws from the uniform distribution on the sphere of radius $\sqrt{d}$, $w_j \sim \operatorname{Unif}\left(\mathbb{S}^{d-1}(\sqrt{d})\right)$, independently of the training inputs. They are drawn once and are not trained.

```quote
Here, ${\bm{\Theta}}\in\mathbb{R}^{N\times d}$ is a matrix whose $i$-th row is the vector ${\bm{\theta}}_{i}$, which is chosen randomly, and independent of the data. [...] Let ${\bm{X}}=({\bm{x}}_{1},\ldots,{\bm{x}}_{n})^{\mathsf{T}}\in\mathbb{R}^{n\times d}$ with $({\bm{x}}_{i})_{i\in[n]}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ and ${\bm{\Theta}}=({\bm{\theta}}_{1},\ldots{\bm{\theta}}_{N})^{\mathsf{T}}\in\mathbb{R}^{N\times d}$ with $({\bm{\theta}}_{a})_{a\in[N]}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ independently. Let the activation function $\sigma$ satisfy Assumption 1, and consider proportional asymptotics $N/d\to\psi_{1}$, $n/d\to\psi_{2}$, as per Assumption 2.
```

## Remarks

The source writes the weights as the rows `θ_a` of a matrix `Θ`, and the number of features as `N`. Its model applies the activation to the inner product of a weight and an input divided by $\sqrt{d}$, which is of order one for weights and inputs of norm $\sqrt{d}$.
