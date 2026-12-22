---
type: definition
kind: property
aliases: [Closure of gradient flow on a function of the parameters]
summary: A function of the parameters moves, under gradient flow of every loss that depends on it alone, by an equation in which only its own value and the initialization appear.
source: "[[marcotte2026intrinsic]]"
locator: "Definition 2.6"
uses: ["[[Gradient flow (definition)]]"]
review: draft
---

Let $\psi$ be a twice continuously differentiable function of the parameters with values in $\mathbb{R}^k$, and let the loss depend on the parameters through it, $\mathcal{L}(\theta) = \mathcal{G}(\psi(\theta))$. By the chain rule, along the [[gradient flow (definition)|gradient flow]] of $\mathcal{L}$ the value $z_t = \psi(\theta_t)$ moves as

$$\frac{\mathrm{d} z_t}{\mathrm{d}t} = - M(\theta_t) \, \nabla \mathcal{G}(z_t), \qquad M(\theta) = \partial\psi(\theta) \, \partial\psi(\theta)^\top ,$$

where $\partial\psi$ is the Jacobian matrix. An initialization $\theta_0$ has the **intrinsic dynamic property** with respect to $\psi$ on an open set $\mathcal{U}$ that contains it if there is one matrix-valued function $\mathcal{K}$ on $\mathbb{R}^k$ such that, for every twice continuously differentiable $\mathcal{G}$,

$$M(\theta_t) = \mathcal{K}\bigl(\psi(\theta_t)\bigr)$$

as long as the gradient flow from $\theta_0$ stays in $\mathcal{U}$. The function $\mathcal{K}$ may depend on $\theta_0$ and not on $\mathcal{G}$. The value then follows the autonomous equation $\mathrm{d}z_t/\mathrm{d}t = -\mathcal{K}(z_t)\nabla\mathcal{G}(z_t)$: training *closes* on it.

```quote
$\theta_{0}$ verifies the intrinsic dynamic property with respect to $\phi$ on some open set $\Omega\ni\theta_{0}$, if there is $K_{\theta_{0}}:\mathbb{R}^{d}\to\mathbb{R}^{d\times d}$ such that, for every $f\in\mathcal{C}^{2}$, the maximal solution $\theta(\cdot)$ of equation 1 on $\Omega$ with $\ell=f\circ\phi$ satisfies $M(\theta(t))=K_{\theta_{0}}(\phi(\theta(t)))$ for each $t$.
```

> [!notation]
> - $\psi$ — a function of the parameters through which the loss depends on them.
> - $z_t$ — the value of that function at time $t$, $z_t = \psi(\theta_t)$, a vector in $\mathbb{R}^k$.
> - $\mathcal{G}$ — the loss as a function of the value of $\psi$, so that $\mathcal{L}(\theta) = \mathcal{G}(\psi(\theta))$.
> - $M(\theta)$ — the matrix $\partial\psi(\theta)\,\partial\psi(\theta)^\top$ that turns the gradient of $\mathcal{G}$ into the velocity of $\psi(\theta_t)$.
> - $\mathcal{U}$ — an open set of parameters that contains the initialization.
> - $\mathcal{K}$ — the matrix $M$ as a function of the value of $\psi$, where such a function exists.

## Remarks

- The property asks for one function $\mathcal{K}$ for all losses, and it asks it of the whole matrix $M(\theta_t)$. For a single loss the velocity of $z_t$ can depend on $z_t$ alone without the property.
- The property is about gradient flow in continuous time and is local: the set $\mathcal{U}$ can be left after a finite time.
- The source names two stronger properties. Under the intrinsic metric property the equality holds on a whole level set of conservation laws near $\theta_0$ (its Definition 2.10). Under intrinsic recoverability the parameters themselves are a function of $\psi(\theta)$ and of the conservation laws (its Definition 2.15). Each implies the next weaker one (its Lemmas 2.11 and 2.16).
- The source writes the function `φ`, the loss of its value `f`, the open set `Ω` and the matrix function `K`; the wiki uses those letters for other things.
