---
type: assumption
summary: The initial parameters of optimistic mirror descent on a bilinear game lie in the column spaces of the game matrix and its transpose, with the start of the previous step at twice that point.
axis: initialization
source: "[[daskalakis2018training]]"
locator: "Section 4, initialization before Theorem 1"
review: draft
---

For the bilinear game $\min_s\max_r s^\top A r$, the initial parameters of [[Optimistic mirror descent]] satisfy

$$s_0\in\mathcal{R}(A), \qquad r_0\in\mathcal{R}(A^\top), \qquad s_{-1}=2s_0, \qquad r_{-1}=2r_0,$$

where $\mathcal{R}(A)$ is the column space of $A$ and $\mathcal{R}(A^\top)$ is the column space of $A^\top$. With this initialization the first update leaves the initial point unchanged.

```quote
Initialization: For the above iteration to be meaningful we need to specify $x_{0},x_{-1},y_{0},y_{-1}$. We choose any $x_{0}\in\mathcal{R}(A)$, and $y_{0}\in\mathcal{R}(A^{T})$, and set $x_{-1}=2x_{0}$ and $y_{-1}=2y_{0}$, where ${\cal R}(\cdot)$ represents the column space of $A$. In particular, our initialization means that the first step taken by the dynamics gives $x_{1}=x_{0}$ and $y_{1}=y_{0}$.
```

> [!notation]
> - $s_t$ — the minimizing player's parameters at step $t$; the source writes them `x_{t}`.
> - $r_t$ — the maximizing player's parameters at step $t$; the source writes them `y_{t}`.
> - $A$ — the matrix of the bilinear game.
> - $\mathcal{R}(A)$ — the column space of $A$.
> - $s_0,r_0$ — the initial parameters.
> - $s_{-1},r_{-1}$ — the parameters at the fictitious step before $0$, used by the optimistic update.

## Remarks

- The source writes the minimizing and maximizing parameter sequences as `x_t` and `y_t`; this note writes $s_t$ and $r_t$, because $x$ and $y$ are the input and label of a supervised model in the notation of the wiki.
- The theorem also assumes $\lVert A\rVert\le 1$ and a small constant step size; both are stated in the statement of [[Optimistic mirror descent converges in the last iterate on bilinear games]] rather than here.
