---
type: definition
kind: procedure
aliases: [SVRG]
summary: A stochastic gradient method for a finite sum that adds a snapshot correction of the per-example gradient to a full gradient evaluated at a past iterate.
axis: algorithm
source: "[[defazio2019ineffectiveness]]"
locator: "Section 1, Eq. (1)"
review: draft
---

The **stochastic variance reduced gradient** method (SVRG) minimizes a finite sum $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$. At a snapshot parameter $\tilde\theta$ it evaluates the full gradient $\nabla_\theta \mathcal{L}(\tilde\theta)$; the per-example gradients $\nabla_\theta \ell_i(\tilde\theta)$ may be stored during the snapshot pass and retrieved, or recomputed when needed. At each step it draws an index $i$ uniformly from $\lbrace1,\dots,n\rbrace$ and updates

$$\theta_t = \theta_{t-1} - \eta \bigl[ \nabla_\theta \ell_i(\theta_{t-1}) - \nabla_\theta \ell_i(\tilde\theta) + \nabla_\theta \mathcal{L}(\tilde\theta) \bigr],$$

where $\eta$ is the step size. Snapshots may be taken at any interval; the paper takes a full gradient pass once an epoch in its experiments. With a mini-batch the same formula uses the average of the per-example terms over the batch.

```quote
In SVRG, training epochs are interlaced with snapshot points
where a full gradient evaluation is performed. The iterate at the
snapshot point $\tilde{w}$ is stored, along with the full gradient
$f^{\prime}(\tilde{w})$. Snapshots can occur at any interval, although
once per epoch is the most common frequency used in practice. The
SGD step $w_{k+1}=w_{k}-\gamma f_{i}^{\prime}(w_{k}),$ using the
randomly sampled data-point loss $f_{i}$ with step size $\gamma$,
is augmented with the snapshot gradient using the control variate
technique to form the SVRG step:

$$w_{k+1}=w_{k}-\gamma\left[f_{i}^{\prime}(w_{k})-f_{i}^{\prime}(\tilde{w})+f^{\prime}(\tilde{w})\right].$$

(1)
```

> [!notation]
> - $\tilde\theta$ — the snapshot parameter at which the full gradient and the per-example gradients are evaluated.

## Remarks

- The source writes the parameters as `w`, the step size as `\gamma`, the per-example loss as `f_i` and the snapshot point as `\tilde{w}`; the wiki writes $\theta$, $\eta$, $\ell_i$ and $\tilde\theta$.
- The step is unbiased: its expectation over the drawn index is the gradient of $\mathcal{L}$ at $\theta_{t-1}$. The source notes that the snapshot term appears in every consecutive step between snapshots, so the steps are correlated ([[defazio2019ineffectiveness]], Section 1).
