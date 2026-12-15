---
type: assumption
summary: The expected norm of the gradient of the loss with respect to the hidden state k lags in the past shrinks geometrically once the lag is past a fixed value.
axis: objective
source: "[[aicher2019adaptively]]"
locator: "Assumption (A-1)"
uses: ["[[Recurrent network (definition)]]"]
implies: []
review: draft
---

For a [[Recurrent network (definition)|recurrent network]] with parameters $\theta$ trained on an additive per-step objective, write $\nu_k$ for the norm of the gradient of the loss at a random step with respect to the hidden state $k$ lags earlier. The assumption is that for the parameters $\theta$ there are a decay factor $\beta \in (0, 1)$ and a lag $\tau \ge 0$ such that

$$\mathbb{E}\,[\nu_{k+1}] \le \beta \, \mathbb{E}\,[\nu_k] \qquad \text{for every } k \ge \tau .$$

The expected norm of the backpropagated gradient shrinks by a fixed factor at every step once the lag is past $\tau$: the network forgets, on average, what happened before the lag $\tau$, geometrically. The source calls it a formalization of the heuristic that the gradients of backpropagation should decay rapidly for steps beyond the memory of the network (Section 1), and it is weaker than the uniform exponential decay of the gradient norms of Eq. (8) of the source, which forces the decay at every lag and with one factor for all lags; the source says that the stability restriction of Miller and Hardt (2019), which implies that uniform decay, prevents the recurrence from learning long-term dependencies (Section 2.2).

```quote
Our relaxation of Eq. (6) is to assume the norm of the backpropagated gradient $\phi_{k}$ decays geometrically, on average for large enough lags $k$. More formally, [...] Assumption (A-1) . For $\theta$ fixed, there exists $\beta\in(0,1)$ and $\tau\geq 0$ such that

$$\mathbb{E}\,[\phi_{k+1}]\leq\beta\cdot\mathbb{E}\,[\phi_{k}]\text{ for all }k\geq\tau$$

This generalizes the vanishing gradient condition to hold in expectation. [...] Eq. (7) is less restrictive than Eq. (8) as $\phi_{k+1}\leq\beta\cdot\phi_{k}$ only occurs for $k>\tau$ and in expectation rather than uniformly.
```

> [!notation]
> - $\nu_k$ — the norm of the gradient of the loss at a random step with respect to the hidden state $k$ lags earlier; the source writes it `\phi_{k}`.
> - $\beta$ — the geometric decay factor of the expected gradient norm for lags beyond $\tau$.
> - $\tau$ — the lag beyond which the geometric decay of the expected gradient norm starts.


## Remarks

- The source gives two examples of parameters that satisfy it without the recurrence being a contraction: a linear recurrence with a nilpotent recurrent matrix, whose gradient vanishes exactly after the nilpotency index although its norm can be arbitrarily large, and an unstable recurrence whose inputs hit a resetting set often enough that the expected gradient shrinks (Section 3.1).
- The assumption is about the parameters $\theta$ at a fixed point of the analysis; the source does not restrict $\theta$ to the set $\Theta_{\beta,\tau}^{X}$ during training, and falls back to a fixed large truncation $K_{\max}$ whenever the iterate leaves that set or the truncation length the bound requires exceeds the computational budget (Section 3.3).
- The assumption restricts the geometry of the objective's gradient along the lag, not the objective itself; the source lists it under the conditions of its bias bound (Theorem 1) and of its convergence theorem for biased gradients (Theorem 2).
- A uniform contraction of the recurrence, $\lVert \partial h_t / \partial h_{t-1} \rVert \le \lambda < 1$ at every step, implies this assumption with $\beta = \lambda$ and $\tau = 0$; the wiki has no note for the uniform contraction, and [[A recurrent network's gradient decays exponentially when its recurrent weights contract]] is the statement of the vanishing that a contraction forces.