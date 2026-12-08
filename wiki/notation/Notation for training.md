---
type: notation
summary: Symbols for losses, risks and the quantities that describe a training run.
---

## Losses

- $\ell(\hat y, y)$ — the loss on one example, for a prediction $\hat y$ and a label $y$.
- $\mathcal{L}(\theta)$ — the training loss: the average of $\ell$ over the training set.
- $R$ — the risk: the expected loss on new data.
- $\mathcal{B}$, $\mathcal{V}$ — the squared bias and the variance into which a risk splits.

## Training runs

- $\eta$ — the learning rate.
- $B$ — the batch size.
- $\lambda$ — the strength of ridge regularization or weight decay.
- $t$ — training time: a number of steps, or continuous time under gradient flow.
- $H = \nabla^2_\theta \mathcal{L}$ — the Hessian of the training loss. Its largest eigenvalue is the sharpness.
