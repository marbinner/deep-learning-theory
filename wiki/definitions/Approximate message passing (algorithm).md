---
type: definition
kind: procedure
aliases: [AMP]
summary: An iterative algorithm that recovers a signal from linear measurements, each step applying a scalar nonlinearity to a gradient-like quantity and correcting the residual by an Onsager reaction term.
source: "[[donoho2009message]]"
locator: "Equations (1), (2); the message-passing equations (15), (16) in the remark"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

For the linear measurement model $y = A x^\star$, where $A$ is an $n \times N$ matrix and $x^\star \in \mathbb{R}^N$ the unknown signal, **approximate message passing** (AMP) is the iteration that, starting from $x^0 = 0$ and $z^{-1} = 0$, updates in every step $t$

$$x^{t+1} = g_t(A^\top z^t + x^t), \qquad z^t = y - A x^t + \frac{1}{\delta} z^{t-1} \left\langle g'_t(A^\top z^{t-1} + x^{t-1}) \right\rangle,$$

where $g_t$ is a scalar nonlinearity applied entrywise, chosen from the prior knowledge of the signal, and $z^t$ is the residual. The third term of $z^t$ is the **Onsager reaction term**: the mean $\langle u \rangle = \sum_i u(i)/N$ of the derivative of the nonlinearity, times the previous residual. In the source the measurement model is noiseless, $y = A x^\star$, with $A$ of aspect ratio $n/N \to \delta$; the nonlinearity $g_t$ depends on the step $t$ only through the current error level.

```quote
Starting from an initial guess $x^{0}=0$, the first order approximate message passing (AMP) algorithm proceeds iteratively according to: [...] Here $\eta_{t}(\,\cdot\,)$ are scalar threshold functions (applied componentwise), $x^{t}\in{\mathbb{R}}^{N}$ is the current estimate of $x_{0}$, and $z^{t}\in{\mathbb{R}}^{n}$ is the current residual. $A^{*}$ denotes transpose of $A$. [...] Iterative thresholding schemes based on [3], [4] lack the crucial term in [2] – namely, $\frac{1}{\delta}z^{t-1}\langle\eta^{\prime}_{t}(A^{*}z^{t-1}+x^{t-1})\rangle$ is not included. We derive this term from the theory of belief propagation in graphical models, and show that it substantially improves the sparsity-undersampling tradeoff.
```

> [!notation]
> - $x^\star$ — the unknown signal or target that the measurements are taken of; the wiki writes the truth with a star above, the source $x_0$.
> - $A$ — the measurement matrix of the linear model $y = A x^\star$: an $n \times N$ matrix with $n < N$, whose entries are independent $\mathcal{N}(0, 1/n)$.
> - $N$ — the number of unknowns of the measurement model: the length of the signal $x^\star$.
> - $z^t$ — the residual of the $t$-th step: the measurement minus the measurement of the current estimate, plus the Onsager correction.
> - $\delta$ — the undersampling fraction $n/N$, held fixed as $n, N \to \infty$ ([[proportional asymptotics]]).
> - $g_t$ — the scalar nonlinearity (denoiser) applied entrywise at step $t$; the source writes it $\eta_t$, a name the wiki reserves for the learning rate.
> - $\langle u \rangle$ — the mean of the entries of a vector $u$, $\sum_i u(i)/N$.

## Remarks

- The algorithm is the large-system approximation of belief propagation (message passing) on the complete bipartite graph with $N$ variable nodes and $n$ measurement nodes: the full message-passing iteration keeps one message per edge, and AMP drops the messages' dependence on the edge index, keeping only the correction of order one that the dropped terms leave behind, the Onsager reaction term. Plain iterative thresholding is the same iteration without that term, and behaves measurably worse: even optimally tuned, it does not achieve the optimal phase diagram, and its phase transition was observed at sparsity values significantly below those of LP-based algorithms (Section I-F of the source; Figure 3).
- The nonlinearity carries the prior knowledge of the signal: soft-thresholding for a sparse signed signal, $\max(u - \lambda\sigma, 0)$ for a nonnegative sparse one, clipping to $[-1, 1]$ for entries bounded in that box (Section I-E of the source; the soft threshold is introduced in Section I-C). Variants replace it by the posterior mean of a generalized linear model (GAMP) or of a matrix prior.