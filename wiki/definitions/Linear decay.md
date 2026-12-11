---
type: definition
kind: procedure
family: schedule
summary: "The learning-rate schedule that lowers the rate by the same amount at every step, from its peak to zero over a set number of steps."
axis: algorithm
aliases: [Linear learning-rate decay]
source: "[[defazio2023optimal]]"
locator: "Section 2, Corollary 2"
about: ["[[Learning rate schedules and warmup]]"]
decay: linear
review: draft
---

**Linear decay** is the learning-rate schedule that, over a run of $T$ steps with a maximum rate $\eta_{\max}$, sets the rate at step $t$ to

$$\eta_t = \eta_{\max}\left(1 - \frac{t}{T}\right), \qquad 0 \le t \le T,$$

so that it falls by the same amount at every step, from $\eta_{\max}$ at the start to zero at the last step. [[defazio2023optimal]] derive it as the schedule that attains the optimal worst-case convergence rate for stochastic gradient descent (Corollary 2), and [[devlin2019bert]] pre-train BERT with a linear decay after a warmup over the first 10,000 steps, in a run of 1,000,000 steps.

```quote
The sequence $x_{t}$ in Corollary 2 is simply stochastic gradient descent ($x_{t+1}=x_{t}-\eta_{t}g_{t}$) equipped with a linear decay learning rate schedule:

$$\eta_{t}=\frac{D}{G\sqrt{T}}\left(1-\frac{t}{T}\right).$$
```

> [!notation]
> - $T$ — the number of steps over which the rate falls from $\eta_{\max}$ to zero.

## Remarks

- The source writes the maximum rate as `D/(G\sqrt{T})` and counts the iterations from 1 to `T`; the formula above writes the maximum as $\eta_{\max}$ and counts the steps from 0, so the rate is $\eta_{\max}$ at step 0 and zero at step $T$.
- A linear decay falls by the same amount at every step, so its derivative with respect to $t$ is the constant $-\eta_{\max}/T$. This is unlike [[Cosine decay]], whose rate of fall is zero at both ends of its cycle and largest in magnitude in the middle.
- In the experiments of the source the decay is preceded by a fixed warmup (Section 3); the entry describes the decay alone, and the warmup is a separate schedule ([[Linear warmup]]).
