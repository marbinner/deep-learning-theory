---
type: assumption
summary: Only the largest Hessian eigenvalue has crossed the stability threshold; under progressive sharpening the central flow holds the sharpness at two over the step size, and otherwise it leaves the edge of stability.
axis: trajectory
source: "[[cohen2025understanding]]"
locator: "Section 3.2.1"
review: draft
---

In the one-unstable-eigenvalue setting, only the largest Hessian eigenvalue has crossed the stability threshold of [[Gradient descent (definition)|gradient descent]], $2/\eta$, so gradient descent oscillates along a single direction, the corresponding eigenvector. The source starts its analysis at the instant when the [[Sharpness (definition)|sharpness]] first reaches $2/\eta$; under progressive sharpening the central flow holds the sharpness at $2/\eta$, and when gradient flow would lower it the central flow leaves the edge of stability.

```quote
We will introduce our time-averaging methodology by analyzing the special case when only the largest Hessian eigenvalue has crossed the critical threshold $2/\eta$, and gradient descent oscillates along a single direction — the corresponding eigenvector. Our fully general analysis, given later in Section 3.2.2, will allow for an arbitrary number of eigenvalues to be at the edge of stability, and for eigenvalues to enter and leave the edge of stability.
```

## Remarks

- This is the special case of the source's Section 3.2.1, used there to derive the central flow with one unstable eigenvalue; the source's general case allows any number of eigenvalues at the threshold.
- The source writes the sharpness as `S(w)`; the wiki writes $\lambda_{\max}(H(\theta))$.
