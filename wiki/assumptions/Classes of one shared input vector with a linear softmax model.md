---
type: assumption
summary: Every sample of a class is the same vector, the standard basis vector of that class, and the model is a linear map trained on the cross-entropy loss.
axis: data
source: "[[kunstner2024heavytailed]]"
locator: "Section 3.3, Simple imbalanced setting"
review: draft
---

The training sample has $q$ classes with frequencies $\omega_1, \ldots, \omega_q$, and every sample of class $k$ is the same vector, the $k$-th standard basis vector $e_k$: the input $x_i$ of a sample of class $k$ is $e_k$. The model is a linear map $V$ trained on the cross-entropy loss with the softmax output, and the source studies its continuous-time limit, gradient flow, and sign descent as a proxy for Adam.

```quote
Consider $c$ classes with frequencies $\pi_{1},...,\pi_{c}$ where all samples from a class are the same, ${\mathbf{x}}_{i}={\mathbf{e}}_{k}$ if $y_{i}=k$, where ${\mathbf{e}}_{k}$ is the $k$th standard basis vector in $\mathbb{R}^{c}\!\!.$ [...] This setting is trivial as a possible solution is ${\mathbf{W}}=\alpha{\mathbf{I}}$ with $\alpha\to\infty$, or taking one step of gradient descent with an arbitrarily large step-size.
```

> [!notation]
> - $q$ — the number of classes; the source writes it `$c$`.
> - $e_k$ — the $k$-th standard basis vector; the source writes it `${\mathbf{e}}_{k}$`.
> - $V$ — the parameter matrix of the linear model; the source writes it `${\mathbf{W}}$`.
> - $\omega_k$ — the frequency of class $k$ in the training sample; the source writes it `$\pi_{k}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.

## Remarks

- The source calls the setting trivial as a learning problem — one large step solves it — and studies it for its dynamics at small step sizes, which already show the separation by class frequencies observed in experiments.
- Because the inputs are aligned with the basis vectors, the setting is biased towards sign descent, as the source notes; on data with non-orthogonal classes large step sizes lead to training instabilities instead.
- The source uses it in [[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]], which states its rates from the zero initialization of [[Weight matrix of the linear softmax model starts at zero]].