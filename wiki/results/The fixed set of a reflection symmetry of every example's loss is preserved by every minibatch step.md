---
type: result
summary: "If a reflection of the weights leaves the loss of every single training example unchanged near the weights that it fixes, stochastic gradient descent never leaves these weights, whatever the batches, the batch size and the learning rate."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023stochastic]]"
locator: "Theorem 3.1, proof in Appendix B.2"
assumes: ["[[Loss of every example symmetric under a reflection near its fixed set]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, regime]
shows: ["[[Invariant set of stochastic gradient descent]]"]
about: ["[[Stochastic collapse]]", "[[Symmetries of the loss landscape]]"]
review: draft
---

Let $Q$ be a symmetric or an orthogonal $p\times p$ matrix, and let $\mathcal{S}=\{\theta:Q\theta=\theta\}$ be the weights that it leaves fixed. Suppose that [[Loss of every example symmetric under a reflection near its fixed set|the loss of every training example is symmetric under $Q$ near $\mathcal{S}$]], exactly or to first order in the distance from $\mathcal{S}$. Then $\mathcal{S}$ is an [[Invariant set of stochastic gradient descent|invariant set of stochastic gradient descent]]: a run that starts in $\mathcal{S}$ stays in $\mathcal{S}$ at every step, for every batch size, every learning rate and every sequence of batches.

```quote
The affine subspace $A=\{\theta\in\mathbb{R}^{d}|Q\theta=\theta\}$ is an invariant set if the loss function $\ell(\theta;x_{i},y_{i})$, for any $i\in[n]$, is approximately $Q$-symmetric around $A$
```

> [!notation]
> - $Q$ — the matrix of the symmetry, symmetric or orthogonal.
> - $\mathcal{S}$ — the set of weights that $Q$ leaves fixed.

## Proof

Appendix B.2. Fix one example, and write $\ell_i(\theta)$ for its loss. By the condition, $\ell_i(Q\theta)$ and $\ell_i(\theta)$ have the same gradient at every point of $\mathcal{S}$. The chain rule then gives $\nabla\ell_i(\theta)=Q^\top\nabla\ell_i(\theta)$ for $\theta\in\mathcal{S}$. Since $Q$ is symmetric or orthogonal, $Q\nabla\ell_i(\theta)=\nabla\ell_i(\theta)$. So the gradient of every example lies in the linear space $\mathcal{S}$, and so does every step.

## Remarks

- **It covers all of training, for the algorithm itself.** No small learning rate and no continuous time are assumed.
- **It says nothing about training that starts outside** $\mathcal{S}$. Whether the set draws in weights that are close to it is a separate question: [[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]] and [[An affine invariant set attracts the diffusion model of SGD if a curvature condition holds in every normal direction]].
- **The symmetry has to hold for every example.** If only the average of the loss over the data is symmetric, the same proof applies to the full gradient and not to the gradient of a batch.
- A step with weight decay also stays in $\mathcal{S}$, because it only adds a multiple of $\theta$, and $\mathcal{S}$ is a linear space. This is a remark of this note. It matters because the networks of the source were trained with weight decay.
- Two uses of the theorem are in [[Dead and duplicated neurons stay so under every minibatch step]].
