---
type: assumption
summary: The oscillation of gradient descent around its time-averaged trajectory lies in the span of the Hessian eigenvectors at the stability threshold.
axis: trajectory
source: "[[cohen2025understanding]]"
locator: "Section 3.2.2 and Appendix A.2.1"
review: draft
---

Decompose the iterates of [[Gradient descent (definition)|gradient descent]] as $\theta_{t}=\overline{\theta}_{t}+\delta_{t}$, where $\overline{\theta}_{t}$ is the time-averaged iterate and $\delta_{t}$ the oscillation. This assumption says the oscillation lies in the span of the Hessian eigenvectors whose eigenvalue equals the threshold $2/\eta$, the [[Critical subspace of the sharpness|critical subspace]] $\mathcal{U}(\overline{\theta}_{t})$: the motion in the remaining directions is neglected.

> [!notation]
> - $\delta_{t}$ — the displacement between the iterate $\theta_t$ and the time-averaged iterate $\overline{\theta}_t$, the oscillation; the source writes it `\delta_{t}`.
> - $\overline{\theta}_{t}$ — the time-averaged iterate; the source writes it `\overline{w}_{t}`.

```quote
Because gradient descent oscillates along the Hessian eigenvectors that are at the edge of stability, we model $\delta_{t}$ as lying within the span of these eigenvectors. [...] Note that by definition of $\overline{w}_{t}$, we have that $\E[\delta_{t}]=0$.
```

## Remarks

- The source justifies the assumption by the success of its experiments, not by a derivation; in the one-unstable-eigenvalue case it reduces to the assumption that only the displacement along the top eigenvector is kept ([[Fast oscillations along a slowly changing top eigenvector]]).
- The source writes the parameters as `w`, the time-averaged iterate as `\overline{w}` and the oscillation as `\delta_{t}`.
- The assumption holds with the eigenvectors whose eigenvalue is exactly $2/\eta$ for the [[Central flow of gradient descent|central flow]], while for gradient descent those eigenvalues fluctuate around $2/\eta$.