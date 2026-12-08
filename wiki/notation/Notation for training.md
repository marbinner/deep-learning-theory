---
type: notation
summary: Symbols for the quantities that describe a training run.
---

## Training runs

- $\eta$ — the learning rate.
- $B$ — the batch size.
- $\lambda$ — the strength of the penalty: of ridge regularization or of weight decay.
- $t$ — training time: a number of steps, or continuous time under gradient flow. As an index it is written below the symbol, as in $\theta_t$.
- $H$ — the Hessian of the training objective, $H = \nabla_\theta^2 \mathcal{L}(\theta)$. Its largest eigenvalue $\lambda_{\max}(H)$ is the sharpness.

With these symbols, gradient descent is $\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t)$, and gradient flow is $\mathrm{d}\theta_t / \mathrm{d}t = -\nabla_\theta \mathcal{L}(\theta_t)$.
