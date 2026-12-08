---
type: result
summary: Gradient flow with small weight decay has two phases, a fast convergence to a stationary manifold followed by a slow drift along it that reduces the parameter norm.
rigor: proved
kind: theorem
provenance: published
source: "[[boursier2025theoretical]]"
locator: "Section 4, Propositions 1 and 2"
assumes: ["[[Smooth training objective with a bounded unregularised gradient flow]]", "[[Stationary manifold with a positive Hessian gap]]"]
review: draft
---

Assume the [[smooth training objective with a bounded unregularised gradient flow]] and the [[stationary manifold with a positive Hessian gap]], and let $\mathcal{M}$ be that manifold. Fix an initialization $\theta_0$ independent of the weight decay strength $\lambda > 0$, and let $\theta_t$ be the gradient flow of

$$\mathcal{L}(\theta) + \frac{\lambda}{2} \lVert \theta \rVert^2$$

started at $\theta_0$. Then, as $\lambda \to 0$:

- **Fast phase.** For every fixed $T > 0$, the trajectory $\theta_t$ converges uniformly on $[0, T]$ to the trajectory of the unregularised gradient flow started at $\theta_0$. The unregularised flow converges to a point of $\mathcal{M}$.
- **Slow phase.** After a time of order $1/\lambda$, the trajectory moves slowly along $\mathcal{M}$. For every $\varepsilon > 0$ and every $T > 0$, the rescaled trajectory $\theta_{t/\lambda}$ converges uniformly on $[\varepsilon, T]$ to the Riemannian gradient flow on $\mathcal{M}$ that decreases $\lVert \theta \rVert^2 / 2$.
- **Endpoint.** The limit points of the regularised flow as $t \to \infty$ and then $\lambda \to 0$ lie among the KKT points of the problem of minimising $\lVert \theta \rVert^2$ subject to the constraint $\theta \in \mathcal{M}$. If the slow flow converges to a strict local minimum $\theta^\star$ of that constrained problem, then the double limit is $\theta^\star$.

> [!notation]
> - $T$ — the length of the finite time interval on which the fast phase is compared.
> - $\varepsilon$ — a positive time offset, so that the slow-phase interval does not include the initial time.

## Proof

In [[boursier2025theoretical]]. The fast phase is Proposition 1, proved by a Grönwall argument in Appendix A.1. The slow phase is Proposition 2, proved in Appendix A.3 by a singular-perturbation argument: the rescaled flow is shown to stay near $\mathcal{M}$ and its projection onto $\mathcal{M}$ is compared with the Riemannian flow. The endpoint statements are Propositions 3 and 4.

## Remarks

- The result is purely about optimization. It does not say that the test risk falls, or that a smaller parameter norm generalizes better; the source argues that the second phase gives a natural explanation of grokking when it does.
- It is a statement about the limit $\lambda \to 0$. For a finite weight decay the two phases are approximated, with the crossover at a time of order $1/\lambda$.
- The limit cannot in general be exchanged: the endpoint reached by first taking $t \to \infty$ and then $\lambda \to 0$ differs from the endpoint of the unregularised flow. That difference is what the theorem identifies as the grokking phase.
- The source writes `w` for the parameter vector, `d` for its dimension, `F` for the objective and `η` for the Hessian gap. Here they are $\theta$, $p$, $\mathcal{L}$ and $\mu$, because $\eta$ is the learning rate and $d$ the input dimension of the wiki.
