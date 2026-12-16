---
type: result
summary: Under a uniform log-Sobolev inequality, the continuous-time mean-field Langevin dynamics decreases the entropy-regularized objective at an exponential rate, twice the log-Sobolev constant times the entropy weight.
rigor: proved
kind: theorem
provenance: published
source: "[[nitanda2022convex]]"
locator: "Theorem 1"
assumes: ["[[The functional is convex]]", "[[The proximal Gibbs distributions satisfy a log-Sobolev inequality]]", "[[Mean-field Langevin dynamics (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Mean-field Langevin dynamics]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the [[Mean-field Langevin dynamics (definition)|mean-field Langevin dynamics]] run in continuous time on the entropy-regularized objective $F(q) + \lambda\,\mathbb{E}_q[\log q]$, with $F$ satisfying [[The functional is convex]] and every [[Proximal Gibbs distribution (definition)|proximal Gibbs distribution]] satisfying [[The proximal Gibbs distributions satisfy a log-Sobolev inequality]] with constant $\alpha$. Writing $q_\star$ for the minimizer of the objective, the optimality gap along the dynamics satisfies

$$F(q_t) + \lambda\,\mathbb{E}_{q_t}[\log q_t] - \bigl(F(q_\star) + \lambda\,\mathbb{E}_{q_\star}[\log q_\star]\bigr) \le \exp(-2\alpha\lambda t)\,\bigl(F(q_0) + \lambda\,\mathbb{E}_{q_0}[\log q_0] - F(q_\star) - \lambda\,\mathbb{E}_{q_\star}[\log q_\star]\bigr)$$

for every $t \ge 0$: the optimality gap decays exponentially at rate $2\alpha\lambda$, set by the log-Sobolev constant and the entropy weight alone, and not by the width of the network or the size of the data.

```quote
#### Theorem 1 .

Let $\{q_{t}\}_{t\geq 0}$ be the evolution described by (8).
Under Assumption 1, 2, we get for $t\geq 0$,

$$\mathcal{L}(q_{t})-\mathcal{L}(q_{*})\leq\exp(-2\alpha\lambda t)(\mathcal{L}(q_{0})-\mathcal{L}(q_{*})).$$
```

## Proof

The source proves it in Section 3.2: it rewrites the nonlinear Fokker–Planck equation of the dynamics as a Wasserstein gradient flow of the objective with the ratio $q_t/s_{q_t}$ inside a logarithm, bounds the time derivative of the objective by the squared norm of that flow, and applies the log-Sobolev inequality of [[The proximal Gibbs distributions satisfy a log-Sobolev inequality]] to trade the norm for the KL divergence, which the convexity of the objective bounds below by the optimality gap (Proposition 1). The argument translates finite-dimensional convex optimization into the space of measures.

## Remarks

- The rate $2\alpha\lambda$ comes from the log-Sobolev inequality playing the role of strong convexity: the source says so, writing that the KL divergence to the proximal Gibbs distribution satisfies an analog of strong convexity, and reading $\operatorname{KL}(q\,\lVert\,s_q)$ as the squared norm of the gradient at $q$ ([[nitanda2022convex]], Section 3.1).
- The result says nothing about a step size: it is the continuous-time dynamics, and its discretization pays an error term ([[The discrete-time mean-field Langevin dynamics converges up to a step-size error]]).
- The constant $\alpha$ is the one of the uniform log-Sobolev inequality, which the source verifies only for two-layer mean-field networks with a smooth loss with bounded derivative, bounded neurons and a quadratic regularizer, and which it bounds exponentially in $1/\lambda$ ([[nitanda2022convex]], Appendix A.1); a smaller entropy weight makes the bound worse.