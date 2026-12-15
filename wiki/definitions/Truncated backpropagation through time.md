---
type: definition
kind: procedure
summary: Stochastic gradient descent on a sequence that runs the backward pass of backpropagation through time only inside each subsequence of a fixed length, carrying the hidden state forward but not the error signal.
axis: algorithm
source: "[[tallec2017unbiasing]]"
locator: "Section 2, Eq. (9)"
uses: ["[[Recurrent network (definition)]]", "[[Stochastic gradient descent (definition)]]"]
review: draft
---

**Truncated backpropagation through time** trains a [[Recurrent network (definition)|recurrent network]] by splitting the input sequence into subsequences of a fixed length $C$, running the forward pass over the whole sequence and carrying the hidden state $h_t$ from one subsequence to the next, but running the backward pass of backpropagation through time only inside each subsequence: the backward recursion that carries the error signal from step $t + 1$ to step $t$,

$$\delta \ell_t = \delta \ell_{t+1} \, \frac{\partial h_{t+1}}{\partial h_t} + \frac{\partial \ell}{\partial h}(h_t, y_t),$$

is reset to its local term $\frac{\partial \ell}{\partial h}(h_t, y_t)$ at the start of every subsequence, so the gradient carries no contribution from the losses of a later subsequence. The state is carried but the error is not; a parameter at step $t$ receives gradient only from the losses of the subsequence that contains $t$, that is from step $t$ up to the end of that subsequence, and nothing from the subsequences after it.

```quote
With truncation length $L<T$, the corresponding equations just drop the recurrent term $\delta\hskip-0.85358pt{\ell}_{t+1}\,\frac{\partial F}{\partial s}(x_{t+1},s_{t},\theta)$ every $L$ time steps, namely,

$\displaystyle\delta\hskip-0.85358pt\hat{\ell}_{t}$
$\displaystyle\mathrel{\mathop{:}}=\begin{cases}\frac{\partial\ell}{\partial s}(s_{t},o^{\ast}_{t})&\text{if $t$ is a multiple of $L$}\\
\delta\hskip-0.85358pt\hat{\ell}_{t+1}\,\frac{\partial F}{\partial s}(x_{t+1},s_{t},\theta)+\frac{\partial\ell}{\partial s}(s_{t},o^{\ast}_{t})&\text{otherwise.}\end{cases}$
```

> [!notation]
> - $C$ — the truncation length: the number of steps the backward pass runs inside each subsequence; the source writes it `L`.
> - $\delta \ell_t$ — the error signal carried back to step $t$ of the backward recursion of backpropagation through time.

## Remarks

- The source writes the state as `s_t`, the loss at step `t` as `ℓ(s_t, o*_t)` and the backward error as `δℓ_t`; this note writes the state $h_t$, the state derivative of the loss at $t$ as $\frac{\partial \ell}{\partial h}(h_t, y_t)$ and the error $\delta \ell_t$, with $\ell$ the per-step loss. The definition is the same for a general parametric dynamical system, as the source states it, and for the simple recurrent network of Eq. (3) of the source; the source writes the transition map `F` and its state `s`, and this note writes the transition as the Jacobian $\frac{\partial h_{t+1}}{\partial h_t}$ of the recurrence.
- The source describes the algorithm as splitting the sequence into evenly sized subsequences and backpropagating only through them, while keeping the internal state; the hidden state at the start of a subsequence thus carries the network's own summary of everything before it, which the source says may contain information about the distant past but is not differentiated through (Sections 1 and 2).
- The full backward recursion of backpropagation through time is Eq. (8) of the source; truncated backpropagation through time is the same recursion with the carried term $\delta \ell_{t+1} \, \frac{\partial h_{t+1}}{\partial h_t}$ dropped every $C$ steps.
- [[Stochastic gradient descent with bounded relative bias converges at a rate that degrades by one over one minus the bias]] states the cost of the bias this estimator introduces, and [[A recurrence with long-delayed influence defeats a fixed truncation]] what it does to training.
