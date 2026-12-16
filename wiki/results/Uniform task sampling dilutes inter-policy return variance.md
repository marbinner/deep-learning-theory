---
type: result
summary: "For task vectors drawn uniformly from the unit sphere, the expected variance of returns across a policy population equals the trace of the behavioral covariance divided by the task dimension."
rigor: proved
kind: proposition
provenance: published
source: "[[bendib2026improving]]"
locator: "Section 4.1, Proposition 4.1, Equation (15)"
assumes: ["[[Discounted Markov decision process]]", "[[Uniform task vector sampling]]", "[[All stationary policies]]"]
independent-of: [data, initialization, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Behavioral space]]"]
review: draft
---

Let $\Psi$ be the [[Behavioral space]] of a discounted Markov decision process with task dimension $m$, let $C_\Psi$ be the covariance matrix of the policy feature occupancies over the policy population, and let $\kappa_1\geq\cdots\geq\kappa_m\geq0$ be its eigenvalues. When the task vector $\zeta$ is drawn according to [[Uniform task vector sampling]],

$$\mathbb{E}_{\zeta\sim\operatorname{Unif}(\mathbb{S}^{m-1})}\left[\operatorname{Var}_{g}(J(g,\zeta))\right]=\frac{1}{m}\sum_{i=1}^m\kappa_i,$$

where $\operatorname{Var}_g$ is the variance of the return across policies in the population, not the estimation variance of a single policy.

```quote
#### Proposition 4.1 (Vanishing Task-Specific Variance) .

Let $z\sim\mathrm{Unif}(\mathbb{S}^{d-1})$ be a task vector.
Let $\Psi\subset\real^{d}$ be the behavioral space, and let $\Sigma_{\Psi}$ denote its covariance matrix. Let $\lambda_{1}\geq\lambda_{2}\geq\dots\geq\lambda_{d}\geq 0$ be the eigenvalues of $\Sigma_{\Psi}$.
Then the expected variance of the returns across the policy population satisfies:

$$\mathbb{E}_{z\sim\mathrm{Unif}(\mathbb{S}^{d-1})}\!\left[\mathrm{Var}_{\pi\sim\Pi}(J(\pi,z))\right]=\frac{1}{d}\sum_{i=1}^{d}\lambda_{i},$$

(15)

and converges to $0$ as $d\to\infty$.
```

> [!notation]
> - $\Psi$ — the behavioral space of feature occupancies.
> - $C_\Psi$ — the covariance matrix of the policy feature occupancies.
> - $\kappa_i$ — the $i$-th largest eigenvalue of $C_\Psi$.
> - $\zeta$ — a task vector on the unit sphere.
> - $J(g,\zeta)$ — the expected discounted return of policy $g$ on task $\zeta$.

## Proof

For a fixed task $\zeta$, the variance over policies is $\zeta^\top C_\Psi\zeta$. Taking the expectation over $\zeta$ uniform on the unit sphere uses $\mathbb{E}[\zeta\zeta^\top]=I_m/m$, whose trace with $C_\Psi$ is $(1/m)\sum_i\kappa_i$.

## Remarks

- The source writes the task vector as `z`, the feature dimension as `d` and the covariance eigenvalues as `\lambda_i`; this note writes $\zeta$, $m$ and $\kappa_i$, because $d$ is the wiki's input dimension and $\lambda$ is the penalty strength.
- The convergence to zero as $m\to\infty$ requires the source's additional assumption that the environment is fixed and its behavioral covariance eigenvalues along the added dimensions tend to zero; the equality itself holds in every dimension. The source notes that the vanishing inter-policy return gap gives weak gradient signals in high-dimensional task spaces.
