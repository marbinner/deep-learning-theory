---
type: assumption
summary: At the endpoint of training the covariance of the per-example gradient over the training sample equals the Hessian of the training objective.
axis: [data, objective]
source: "[[jastrzebski2018three]]"
locator: "Section 2.2, Assumption 2"
review: draft
---

At the endpoint of training, the covariance $\Gamma$ of the per-example gradient over the training sample equals the Hessian $H$ of the training objective at that point:

$$\Gamma = H .$$

> [!notation]
> - $\Gamma$ — the covariance of the per-example gradient over the training sample.

```quote
The covariance of the gradients and the Hessian of the loss approximation are approximately equal, i.e. we can sufficiently assume $\mathbf{C}=\mathbf{H}$. A closeness of the Hessian and the covariance of the gradients in practical training of DNNs has been argued before Sagun et al. (2017); Zhu et al. (2018). In Appendix A we discuss conditions under which $\mathbf{C}=\mathbf{H}$.
```

## Remarks

- The assumption is joint by nature: the covariance is taken over the training examples, and the Hessian is of the loss on them. The paper argues in Appendix A that the two agree for a realizable probabilistic model whose second derivative of the likelihood is negligible near the optimum.
- The assumption makes the gradient noise anisotropic in the same directions as the curvature: the noise is large where the loss rises quickly.
