---
type: assumption
summary: "A single stochastic gradient step on the square loss is taken from the random initialization, using a batch of size one that contains the chosen input."
axis: algorithm
source: "[[hanin2019finite]]"
locator: "Section 2, before Theorem 2"
review: draft
---

The network is at its random initialization, the loss is the square loss, and $\hat\Theta_1(x,x)-\hat\Theta_0(x,x)$ denotes the change of the on-diagonal neural tangent kernel at the fixed input $x$ after one step of stochastic gradient descent with a batch of size one containing $x$ and learning rate $\eta$.

```quote
Our next result shows that when $\mathcal{L}$ is the square loss $K_{\mathcal{N}}(x,x)$ is not frozen during training. To state it, fix an input $x\in{\mathbb{R}}^{n_{0}}$ to $\mathcal{N}$ and define $\Delta K_{\mathcal{N}}(x,x)$ to be the update from one step of SGD with a batch of size $1$ containing $x$ (and learning rate $\lambda$).
```

## Remarks

- The condition is about one step at initialization, not about the accumulated change of the kernel over a training run.
- The source writes $\lambda$ for the learning rate; this wiki writes $\eta$.
