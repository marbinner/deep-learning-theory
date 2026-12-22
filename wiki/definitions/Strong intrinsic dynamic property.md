---
type: definition
kind: property
summary: The intrinsic dynamic property, required also for losses that are only piecewise twice continuously differentiable in the function of the parameters.
source: "[[marcotte2026intrinsic]]"
locator: "Appendix I, Definition I.2"
uses: ["[[Intrinsic dynamic property]]"]
review: draft
---

In the setting of the [[intrinsic dynamic property]], an initialization $\theta_0$ has the **strong intrinsic dynamic property** with respect to $\psi$ on an open set $\mathcal{U}$ if one function $\mathcal{K}$ satisfies $M(\theta_t) = \mathcal{K}(\psi(\theta_t))$ for every $\mathcal{G}$ that is piecewise twice continuously differentiable, along every continuous path from $\theta_0$ that follows the gradient flow wherever $\mathcal{G}$ is differentiable at $\psi(\theta_t)$, as long as the path is in $\mathcal{U}$.

```quote
$\theta_{0}$ verifies the strong intrinsic dynamic property with respect to $\phi$ on some open set $\Omega\ni\theta_{0}$, if there is $K_{\theta_{0}}:\mathbb{R}^{d}\to\mathbb{R}^{d\times d}$ such that: if $\theta(\cdot)\in\mathcal{C}^{0}$ satisfies $\theta(0)=\theta_{0}$ and $\dot{\theta}(t)=-\nabla\ell(\theta(t))$ with $\ell=f\circ\phi$, where $f$ is piecewise $\mathcal{C}^{2}$, whenever $\theta(t)\in\Omega$ and $f$ is differentiable at $\phi(\theta(t))$, then $M(\theta(t))=K_{\theta_{0}}(\phi(\theta(t)))$ holds for each $t$ such that $\theta(t)\in\Omega$.
```

## Remarks

- More losses are tested than in the [[intrinsic dynamic property]], so the strong property implies the ordinary one. A proof that the strong property fails does not show that the ordinary one fails ([[tao2026when]], Section 2).
