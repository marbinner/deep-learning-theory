---
type: assumption
summary: The error on a task is the expected squared distance between the network output and the noiseless target over the latent factor.
axis: objective
source: "[[li2025optimal]]"
locator: "Section 3.1, Eq. (3)"
review: draft
---

The loss of the network with weight matrix $M$ on task $\mu$ is the squared error averaged over the latent factor $s \sim \mathcal{N}(0, I_r)$ with no label noise, $\varepsilon_\mu[M] = \mathbb{E}_s \lVert y^\star - M x \rVert^2$. The final error is the sum over the $P$ tasks of this error after learning all tasks, divided by the target dimension $q$:

$$\varepsilon_f = \frac{1}{q}\sum_{\mu=1}^{P}\varepsilon_\mu[M_P].$$

```quote
We evaluate the performance of the network for the $\mu$-th task using the mean squared error: [...] where $\left\langle\cdot\right\rangle_{\bm{s}}$ represents expectation over latent $\bm{s}\sim\mathcal{N}(\bm{0},I)$. [...] Denoting the network parameter after learning of the last, $P$-th, task by $W_{P}$, the final error is defined by $\displaystyle\epsilon_{f}\equiv\frac{1}{N_{y}}\sum_{\mu=1}^{P}\epsilon_{\mu}[W_{P}].$ (4)
```

> [!notation]
> - $\varepsilon_\mu$ — the expected squared error of the network on task $\mu$; $\varepsilon_f$ is the final error after learning all tasks.
> - $M$ — the weight matrix of the linear network; $M_P$ is the weight matrix after learning the last task.
> - $P$ — the number of tasks.
> - $\mu$ — the index of a task.
> - $r$ — the dimension of the latent factor.
> - $s$ — the latent factor shared by the inputs and targets of a task.
> - $q$ — the dimension of the target vector.

## Remarks

- The source writes the task error as a symbol with the Greek letter epsilon, which this note writes $\varepsilon$; it writes the weight matrix and target dimension as `W` and `N_y`, which this note writes $M$ and $q$. The target has no noise.
