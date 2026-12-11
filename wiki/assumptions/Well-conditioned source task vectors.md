---
type: assumption
summary: The true task vectors are of unit scale and jointly well conditioned, so together they cover every direction of the representation space.
axis: target
source: "[[du2021fewshot]]"
locator: "Assumption 4.3"
implies: ["[[Task diversity]]"]
review: draft
---

Let $w_j^\star \in \mathbb{R}^m$ be the true task vector of source task $j$, for $j \in [T]$, with $\lVert w_j^\star \rVert = \Theta(1)$. The source tasks are **well conditioned** when

$$\lambda_{\min}\!\left(\sum_{j \in [T]} w_j^\star w_j^{\star\top}\right) \geq \Omega\!\left(\frac{T}{m}\right),$$

that is, when the smallest singular value of the matrix of task vectors is of the same order as the largest, since the sum of the squared norms of the task vectors is $\Theta(T)$.

```quote
Assumption 4.3 (diverse source tasks) . The matrix $W^{*}=[{\bm{w}}_{1}^{*},\ldots,{\bm{w}}_{T}^{*}]\in\mathbb{R}^{k\times T}$ satisfies $\sigma_{k}^{2}(W^{*})\geq\Omega(\frac{T}{k})$. [...] Thus, Assumption 4.3 is equivalent to saying that $\frac{\sigma_{1}(W^{*})}{\sigma_{k}(W^{*})}=O(1)$. Roughly speaking, this means that $\{{\bm{w}}_{t}^{*}\}_{t\in[T]}$ can cover all directions in $\mathbb{R}^{k}$.
```

> [!notation]
> - $T$ — the number of training tasks.
> - $w_j^\star$ — the true task vector of source task $j$.

## Remarks

- The source writes the number of source tasks as `T` and the target task as `T+1`; this note writes $T$ for the source tasks and calls the target task $0$, as [[Two-stage transfer learning (definition)]] does. It writes the number of features as `k` and the smallest singular value as `\sigma_k`, which this note writes $m$ and the smallest eigenvalue of $\sum_j w_j^\star w_j^{\star\top}$, because $k$ is an index and $\sigma$ is the standard deviation of the label noise in this wiki.
- The condition is the linear-algebraic form of [[Task diversity]]: [[tripuraneni2020theory]] say that their definition of diversity, stated for general function classes, "exactly recovers" the notion of diversity of [[du2021fewshot]] when the task functions are linear and the loss is the squared loss (Section 3.3). The condition is about the directions the task vectors span, not about their number: many task vectors that all point in one direction do not meet it.
- Task vectors drawn independently from a distribution whose covariance has a bounded condition number meet the condition with high probability, as the source notes after the assumption.
