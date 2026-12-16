---
type: definition
kind: procedure
summary: Stochastic gradient descent whose step uses the orthogonal projection of the stochastic gradient onto a chosen subspace instead of the gradient itself.
axis: algorithm
source: "[[song2024does]]"
locator: "Section 3, Dom-SGD and Bulk-SGD"
review: draft
---

**Subspace-projected stochastic gradient descent** modifies each step of [[Stochastic gradient descent (definition)|stochastic gradient descent]] by replacing the stochastic gradient with its orthogonal projection onto a chosen subspace before taking the step. When the subspace is the dominant subspace of the loss Hessian the update is Dom-SGD, and when it is the orthogonal complement, the bulk subspace, the update is Bulk-SGD.

```quote
In the same settings as before, whenever 1 occurs, consider the following updates where each update of SGD is projected onto the dominant subspace: [...] To further strengthen our main observation, we conduct another set of experiments, wherein we switch from SGD to the following update scheme: [...] Essentially, Bulk-SGD discards the majority of the stochastic gradient $g_{t}$ by removing its dominant component.
```

## Remarks

- The paper recomputes the dominant subspace at every step when running Dom-SGD, so the projection may vary with the parameter (Section 3.2).
- The projection onto the dominant subspace discards the bulk component and the projection onto the bulk subspace discards the dominant component; [[song2024does]] uses the two projections to test where the learning happens.
