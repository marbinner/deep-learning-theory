---
type: result
summary: Task arithmetic on one-epoch task vectors equals multitask training exactly, and after k epochs differs from it only by a curvature-controlled second-order term in the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2025vectors]]"
locator: "Theorem 1, Section 2 and Appendix A.1"
assumes: ["[[Full-batch gradient descent on empirical task losses]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]", "[[Task arithmetic (definition)]]"]
review: draft
---

Under [[Full-batch gradient descent on empirical task losses|full-batch gradient descent]] with learning rate $\eta$ on each task's empirical loss, the model of [[Task arithmetic (definition)|task arithmetic]] with scaling $\alpha$, $\theta_{\mathrm{TA}}^{(k)} = \theta_{\mathrm{pre}} + \alpha \sum_t \tau_t^{(k)}$, equals the model $\theta_{\mathrm{MT}}^{(k)}$ of joint training on the summed loss with learning rate $\alpha\eta$ after one epoch, and after $k > 1$ epochs differs from it by a second-order term of order $\eta^2$ plus higher-order corrections $O(\eta^3)$:

$$\theta_{\mathrm{TA}}^{(1)} = \theta_{\mathrm{MT}}^{(1)}, \qquad \theta_{\mathrm{TA}}^{(k)} = \theta_{\mathrm{MT}}^{(k)} + \eta^2 C\big(\{\theta_{\mathrm{MT}}^{(j)}\}_{j=1}^{k-2}\big) + O(\eta^3),$$

where $C$ collects the products of Hessians of the task losses with their gradients along the multitask iterates, as in equation (13) of the source.

```quote
Let $\theta_{\text{TA}}^{(k)}=\theta_{\text{base}}+{\alpha}\sum_{t=1}^{T}\tau_{t}^{(k)}$ be the model obtained using vanilla task arithmetics. Using the same notation of Theorem 1, it holds that

$\displaystyle\theta_{\text{TA}}^{(1)}=\theta_{\text{MT}}^{(1)}$

$\displaystyle\theta_{\text{TA}}^{(k)}=\theta_{\text{MT}}^{(k)}+\eta^{2}C(\{\theta_{\text{MT}}^{(j)}\}_{j=1}^{k-2})+O(\eta^{3})\;\;\;\text{for}\ k>1$
```

> [!notation]
> - $C(\cdot)$ — the curvature term of Theorem 1 of the source: a sum over tasks of Hessians of the task losses applied to gradient sums along the multitask iterates (its Equation (13)).
> - $\alpha$ — the scaling coefficient that task arithmetic applies to the multitask vector; the source writes it in the learning rate $\alpha \eta$ of the multitask run.

## Remarks

- The source writes the pretrained weights as `theta_base` and the multitask model as `theta_MT`; the theorem is Theorem 1 of the paper, restated in Appendix A.1.
- The bound [[A bound on the curvature term holds for feed-forward networks with bounded weights and activations]] makes $C$ explicit for a class of architectures; the exact one-epoch equivalence holds whatever the model.