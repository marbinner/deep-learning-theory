---
type: definition
kind: procedure
summary: "The meta-learning update of Finn, Abbeel and Levine: one gradient step on the loss of each sampled task, then a step of the meta-optimizer on the losses of the updated parameters across tasks."
axis: algorithm
source: "[[finn2017model]]"
locator: "Section 2.2, Eq. (1)"
review: draft
---

Let $\mathcal{T}_1, \dots, \mathcal{T}_{M}$ be tasks drawn from a distribution over tasks, and let $\ell_{\mathcal{T}_i}(f(\cdot; \theta))$ be the loss of task $i$ on a model $f$ with parameters $\theta$. **Model-agnostic meta-learning (MAML)** alternates two updates. The *inner loop* takes, for each task, one step of gradient descent on that task's loss:

$$\theta_i' = \theta - \alpha \nabla_\theta \ell_{\mathcal{T}_i}(f(\cdot; \theta)),$$

with step size $\alpha$, and the *meta-loop* moves the parameters $\theta$ against the losses of the updated models across the tasks:

$$\theta \leftarrow \theta - \beta_{\mathrm{m}}\, \nabla_\theta \sum_{i=1}^{M} \ell_{\mathcal{T}_i}(f(\cdot; \theta_i')),$$

with meta step size $\beta_{\mathrm{m}}$. The gradient of the meta-objective passes through the inner-loop update: its computation needs a second backward pass through the model.

```quote
In our method, the updated parameter vector $\theta_{i}^{\prime}$ is computed using one or more gradient descent updates on task $\mathcal{T}_{i}$. [...] The MAML meta-gradient update involves a gradient through a gradient. Computationally, this requires an additional backward pass through $f$ to compute Hessian-vector products, which is supported by standard deep learning libraries such as TensorFlow (Abadi et al., 2016).
```

> [!notation]
> - $\mathcal{T}_i$ — task $i$: one learning problem, drawn from a distribution over tasks.
> - $M$ — the number of meta-training tasks.
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.
> - $\beta_{\mathrm{m}}$ — the meta step size, the step of the meta-optimizer on the meta-objective.

## Remarks

- The parameters after the inner-loop step, written $\theta_i'$, are the initialization $\theta$ minus one gradient step on the loss of task $i$; the wiki's $\theta$ is the initialization.
- The source writes the inner step size as `alpha` and the meta step size as `beta`, and this note writes the meta step size as $\beta_{\mathrm{m}}$; the source says the inner step size $\alpha$ may be fixed as a hyperparameter or meta-learned, and lists `alpha` and `beta` as step size hyperparameters; the source computes the inner gradient on $K$ examples of the task and the meta-gradient on a second set of examples of the same tasks (its Algorithm 2). This note writes the number of tasks $M$; the source samples a batch of tasks per meta-iteration without naming its size.
- The number of inner-loop steps generalizes: the source states the algorithm for one or more gradient updates, and this note states the update for one, which is the case the source analyses (its Section 2.2).
- Dropping the backward pass through the inner loop — treating the inner-gradient map as the identity — gives first-order MAML, which [[nichol2018first]] analyse.
- The source reports no theorem about the meta-objective; what it establishes is empirical: state-of-the-art results on two few-shot image classification benchmarks, good few-shot regression, and faster adaptation in reinforcement learning (its Section 5).