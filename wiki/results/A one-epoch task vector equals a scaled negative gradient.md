---
type: result
summary: Under full-batch gradient descent with learning rate eta, the multitask vector after one epoch of fine-tuning is exactly minus eta times the gradient of the summed task losses at the pretrained weights.
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2025vectors]]"
locator: "Proposition 1, Section 2.2 and Appendix A.1"
assumes: ["[[Full-batch gradient descent on empirical task losses]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]"]
review: draft
---

Under [[Full-batch gradient descent on empirical task losses|full-batch gradient descent]] with a fixed learning rate $\eta$, when each task is fine-tuned for one epoch from the pretrained weights $\theta_{\mathrm{pre}}$, the [[Task vector|multitask vector]] $\tau_{\mathrm{MT}} = \sum_{t} \tau_t$ — the sum of the task vectors — is exactly

$$\tau_{\mathrm{MT}}^{(1)} = -\eta \, \nabla \sum_{t \in T} \overline{L}_t(\theta_{\mathrm{pre}}),$$

minus $\eta$ times the gradient of the summed task losses at the pretrained weights.

```quote
Let $\left\{\theta^{(k)}_{t}\right\}_{t=1}^{|T|}$ be a set of models obtained by finetuning the base model $\theta_{\text{base}}$ for $k$ epochs on tasks $T$ using GD with a learning rate $\eta$ [...] Finally, let $\theta_{\text{MT}}^{(k)}$ represent the model obtained by minimizing the combined loss $\sum_{i=1}^{|T|}\overline{L}_{i}$ for $k$ epochs using GD with a learning rate of $\alpha\eta$. It holds that

$\displaystyle\tau^{(1)}_{\text{MT}}=-\eta\nabla\sum_{t\in T}\overline{L}_{t}(\theta_{\text{base}})$
```

> [!notation]
> - $T$ — the set of tasks.
> - $\alpha$ — the scaling coefficient that task arithmetic applies to the multitask vector; the source writes it in the learning rate $\alpha \eta$ of the multitask run.

## Remarks

- The proposition also gives the multi-epoch case, equation (12) of the source: for $k > 1$ the multitask vector is minus $\eta$ times the sum of the per-task gradients at the multitask iterates, plus a curvature term of order $\eta^2$ plus $O(\eta^3)$; [[Task arithmetic approximates multitask training up to a second-order term]] states its consequence for task arithmetic.
- The single-task case is immediate: one epoch of full-batch gradient descent on one task's loss moves the weights by exactly $-\eta \nabla \overline{L}_t(\theta_{\mathrm{pre}})$, the source's own remark before the roadmap of Section 2.2.