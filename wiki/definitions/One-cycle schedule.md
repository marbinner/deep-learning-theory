---
type: definition
kind: procedure
family: schedule
aliases: [Triangular learning rate policy, One-cycle policy]
summary: The learning-rate rule that raises the rate linearly from a minimum to a maximum over a set number of steps and then lowers it linearly back, the triangular policy that introduces the cyclical learning rates.
axis: algorithm
source: "[[smith2017cyclical]]"
locator: "Section 3.1"
warmup: yes
decay: linear
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

The **one-cycle schedule** — the `triangular` learning rate policy of [[smith2017cyclical]] — sets the learning rate at step $t$ to

$$\eta_t = \eta_{\min} + (\eta_{\max} - \eta_{\min})\left(1 - \left|\frac{t}{T} - 1\right|\right),$$

with $0 \le t \le 2T$: the rate rises linearly from the minimum $\eta_{\min}$ to the maximum $\eta_{\max}$ over the first $T$ steps and then falls linearly back to $\eta_{\min}$ over the next $T$, one cycle of length $2T$, with $T$ the input parameter `stepsize`. The source adopts this triangular window — "linearly increasing then linearly decreasing" — as the simplest of the functional forms it tried, a triangular (linear), a Welch (parabolic) and a Hann (sinusoidal) window, which it reports produced equivalent results; it is the base of its cyclical learning rates (CLR), which repeat the cycle over the run and add two variants: `triangular2`, which halves the difference $\eta_{\max} - \eta_{\min}$ at the end of each cycle, and `exp_range`, in which both boundaries decline by a factor $\gamma^{t}$ with $\gamma$ a constant.

```quote
That is, one sets minimum and maximum boundaries and the learning rate cyclically varies between these bounds. [...] Experiments with numerous functional forms, such as a triangular window (linear), a Welch window (parabolic) and a Hann window (sinusoidal) all produced equivalent results

This led to adopting a triangular window (linearly increasing then linearly decreasing), which is illustrated in Figure 2, because it is the simplest function that incorporates this idea. The rest of this paper refers to this as the $triangular$ learning rate policy.

[...]

In addition to the triangular policy, the following CLR policies are discussed in this paper:

- 1.

$triangular2$; the same as the $triangular$ policy except the learning rate difference is cut in half at the end of each cycle. This means the learning rate difference drops after each cycle.

- 2.

$exp\_range$; the learning rate varies between the minimum and maximum boundaries and each boundary value declines by an exponential factor of $gamma^{iteration}$.
```

> [!notation]
> - $T$ — the number of steps of one half of the cycle, from the minimum to the maximum rate; the source writes it `stepsize` and defines it as half the period or cycle length.
> - $\eta_{\max}$ — the maximum learning rate at the peak of the cycle; the source writes it `max_lr` for the boundary of the cycle.
> - $\eta_{\min}$ — the minimum learning rate at the ends of the cycle; the source writes it `base_lr`.
> - $\gamma$ — the exponential factor by which the boundaries of `exp_range` decline at every step; the source writes it `gamma`.

## Remarks

- The source updates the rate at each iteration of the code it gives — the Torch7 code of Section 3.1 and the Caffe code of Appendix A — and counts `stepsize` in iterations; the formula above indexes the step by the wiki's $t$ and leaves that counting as the source states it. The Torch7 code computes the rate as $\eta_{\min} + (\eta_{\max} - \eta_{\min})\max(0, 1 - |x|)$ with $x = (t \bmod 2T)/T - 1$, which the formula above rewrites without the modulo for one cycle; the Caffe code computes `x` as `(itr - (2*cycle+1)*stepsize)/stepsize` with `cycle = itr/(2*stepsize)`, the sawtooth of one half-cycle rather than of a whole cycle, and applies the same triangular factor to it.
- The rate reaches $\eta_{\min}$ at both ends of the cycle and $\eta_{\max}$ at its middle, so it never falls below the minimum; [[smith2017cyclical]] recommend that the bounds come from an LR range test — one short run in which the rate rises linearly while the accuracy is plotted against it — with the base bound set to a third or a quarter of the largest converging rate, and that `stepsize` be set to 2 to 10 times the number of iterations in an epoch (Section 3.3, Section 3.2).
- The policy in this entry is the single cycle the source calls `triangular`; its cyclical learning rates, [[Cyclical learning rates]], repeat that cycle over the run, and this entry records the rise-and-fall rule with `warmup: yes`, since the first half-cycle raises the rate. The two variants of the same family are `triangular2` and `exp_range` (Section 3.1). The alias `CLR`, which the source reserves for the whole family of cyclical policies, belongs to [[Cyclical learning rates]].
- The evidence the source gives is empirical: on CIFAR-10 with the Caffe architecture the `triangular2` policy — the cycle of this entry with its difference halved every cycle — reaches the 81.4% test accuracy of the fixed-rate baseline in 25,000 iterations against 70,000, while a `decay` policy that only lowers the rate reaches 78.5%, which the source reads as evidence that both raising and lowering the rate are essential to the benefit (Section 4.1.1, Table 1); the paper proves nothing about the schedule.
