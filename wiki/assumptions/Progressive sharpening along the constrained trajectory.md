---
type: assumption
summary: Along the projected trajectory of gradient descent on the stable set, the gradient of the loss has a negative inner product with the gradient of the sharpness, so the sharpness rises along that trajectory.
axis: trajectory
source: "[[damian2023self]]"
locator: "Assumption 1"
about: ["[[Progressive sharpening]]"]
review: draft
---

Let $L$ be the training loss, $H(\theta)=\nabla_\theta^2 L(\theta)$ its Hessian, and $\lambda_{\max}(H(\theta))$ its largest eigenvalue. Let $\mathcal{M}$ be the set of points where $\lambda_{\max}(H(\theta))\le 2/\eta$ and the gradient of $L$ has no component along the top Hessian eigenvector, and let $\theta^\dagger_t$ be the iterates of projected gradient descent on $\mathcal{M}$: each step of [[Gradient descent (definition)|gradient descent]] is followed by the projection onto $\mathcal{M}$. The assumption is that at every iterate $\theta^\dagger_t$,

$$-\nabla_\theta L(\theta^\dagger_t)^\top \nabla_\theta \lambda_{\max}\bigl(H(\theta^\dagger_t)\bigr) > 0,$$

that is, the negative gradient of the loss makes an acute angle with the direction in which the sharpness increases, so the sharpness rises along the constrained trajectory.

```quote
Our key assumption is the existence of progressive sharpening along the constrained trajectory, which is captured by the progressive sharpening coefficient $\alpha(\theta)$: [...] $\alpha(\theta^{\dagger}_{t})>0$.
```

> [!notation]
> - $\mathcal{M}$ — the set of stable points: where the sharpness is at most $2/\eta$ and the gradient of the loss has no component along the top Hessian eigenvector.

## Remarks

- The source names the left-hand side the progressive sharpening coefficient and writes the sharpness as `S(\theta)`; the wiki writes it $\lambda_{\max}(H)$, because $S$ is the training sample. The source writes the loss as `L`; the wiki writes it $\mathcal{L}$.
- The condition is stated for the iterates of the constrained trajectory, which the source defines after the first time the sharpness reaches $2/\eta$. It says nothing about the unconstrained iterates before that time.
- The assumption is a condition on the run, not on the setup: it is what the run does, which nobody chooses. [[cohen2021gradient]] states the phenomenon it captures as an observation, and [[li2022analyzing]] proves the analogous rise of the sharpness for a two-layer linear network; neither source states this assumption.
