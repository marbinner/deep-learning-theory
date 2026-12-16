---
type: result
summary: Gradient descent with a small constant step size on an objective with a bounded Hessian converges to a strict saddle from a set of initializations of measure zero, with no assumption that the critical points are isolated.
rigor: proved
kind: theorem
provenance: published
source: "[[panageas2016gradient]]"
locator: "Section 2, Theorem 2"
assumes: ["[[The Hessian at the critical points is bounded in operator norm]]", "[[Small constant learning rate]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
excludes: ["[[Strict saddle]]"]
uses: ["[[Strict saddle]]", "[[Critical point]]"]
review: draft
---

Let $\mathcal{L}$ be a twice continuously differentiable training objective on $\mathbb{R}^p$ whose Hessian is bounded in operator norm by $U < \infty$ at every parameter vector, and run [[Gradient descent (definition)|gradient descent]] $\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t)$ from $\theta_0$ with a constant step size $\eta$ below $1/U$. Then the set of initializations $\theta_0$ from which the iterates converge to a [[Strict saddle|strict saddle]] has Lebesgue measure zero, with no assumption that the [[Critical point|critical points]] of $\mathcal{L}$ are isolated: they may form a continuum, as the line of strict saddles in the source's Section 4.1 example does.

```quote
[Non-isolated] Let $f:\mathbb{R}^{N}\to\mathbb{R}$ be a twice continuously differentiable function and $\sup_{\mathbf{x}\in\mathbb{R}^{N}}\left\|\nabla^{2}f(\mathbf{x})\right\|_{2}\leq L<\infty$. The set of initial conditions $\mathbf{x}\in\mathbb{R}^{N}$ so that gradient descent with step-size $0<\alpha<1/L$ converges to a strict saddle point is of (Lebesgue) measure zero, without the assumption that critical points are isolated.
```

## Proof

The source proves it in Section 3 with the centre-stable manifold theorem. Under the bound on the Hessian the map of one step is a diffeomorphism, and at a strict saddle its Jacobian has an eigenvalue greater than one, so the local set that converges to the saddle is a centre-stable manifold of measure zero, and its countable union of preimages under the diffeomorphism is the set of initial points that converge to the saddle; the argument does not use that the saddle is an isolated point of the critical set.

## Remarks

- The source writes the objective `f`, the parameter vector `x`, the space with `N` of its parameters, the step size `$\alpha$` and the Hessian bound `L`; the wiki writes $\mathcal{L}$, $\theta$, $\mathbb{R}^p$, $\eta$ and $U$.
- The statement is about the *set of initializations* of measure zero, not about the probability of an event: it holds for every initialization outside that set, and a distribution that puts no mass on the set draws from it almost surely, while a distribution concentrated on it does not.
- The theorem says nothing about how long the escape takes. [[Gradient descent takes exponential time to escape a chain of strict saddles]] is a function on which it holds and on which the escape nonetheless takes exponentially many steps, so the measure-zero statement and a polynomial time guarantee are different claims.
- The source's Theorem 3 is the same statement on an open convex set that one step of gradient descent maps into itself, where the Hessian need not be bounded outside that set; its Theorem 4 gives a necessary condition on the step size for convergence to local minima from almost every initialization.
- The result is a first-order statement: it holds for every [[Strict saddle]], of whatever index, even when the Hessian is singular, and says nothing about the rate, about the [[Index of a critical point|index]] of the saddle avoided, about which local minimum is reached, or about degenerate critical points with no negative eigenvalue ($\lambda_{\min} = 0$).