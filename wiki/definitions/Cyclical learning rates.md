---
type: definition
kind: procedure
family: schedule
aliases: [CLR, Cyclical learning rate policies]
summary: The learning rate swept cyclically up and down between a minimum and a maximum boundary over the run, in place of tuning one value and a schedule for it.
axis: algorithm
source: "[[smith2017cyclical]]"
locator: "Section 3.1"
about: ["[[Learning rate schedules and warmup]]"]
warmup: yes
review: draft
---

**Cyclical learning rates** (CLR) are the learning-rate policies of [[smith2017cyclical]] that let the global learning rate vary cyclically between a minimum and a maximum boundary instead of being set to a single value or a schedule tuned by hand: one sets the two bounds, and the rate sweeps between them, rising to the maximum and falling back, over and over through training. The base policy is the repetition of the [[One-cycle schedule|one-cycle schedule]] — a linear rise to $\eta_{\max}$ and a linear fall back to $\eta_{\min}$ over each cycle — over the whole run, so at step $t$ the rate is

$$\eta_t = \eta_{\min} + (\eta_{\max} - \eta_{\min})\left(1 - \left|\frac{t \bmod 2T}{T} - 1\right|\right),$$

with $T$ the source's `stepsize`, half the cycle, so the rate takes $2T$ steps to return to its minimum and peaks once in each cycle; the policy never starts from zero, the first step of the first cycle being $\eta_{\min}$. The source tried the triangular window against a Welch (parabolic) and a Hann (sinusoidal) window, which it reports produced equivalent results, and names two further variants of the same family, `triangular2`, which halves $\eta_{\max} - \eta_{\min}$ at the end of each cycle, and `exp_range`, in which both bounds decline by an exponential factor. The source estimates the two bounds from a short linearly increasing run — the LR range test — and separately says it is often good to set `stepsize` to 2 to 10 times the number of iterations in an epoch, the final accuracy being robust to the cycle length.

```quote
This paper describes a new method for setting the learning rate, named cyclical learning rates, which practically eliminates the need to experimentally find the best values and schedule for the global learning rates. [...] Instead of monotonically decreasing the learning rate, this method lets the learning rate cyclically vary between reasonable boundary values. [...] That is, one sets minimum and maximum boundaries and the learning rate cyclically varies between these bounds. Experiments with numerous functional forms, such as a triangular window (linear), a Welch window (parabolic) and a Hann window (sinusoidal) all produced equivalent results This led to adopting a triangular window (linearly increasing then linearly decreasing), which is illustrated in Figure 2, because it is the simplest function that incorporates this idea. The rest of this paper refers to this as the $triangular$ learning rate policy.
```

> [!notation]
> - $T$ — the number of steps of one half of the cycle, from the minimum to the maximum rate; the source writes it `stepsize` and defines it as half the period or cycle length.
> - $\eta_{\max}$ — the maximum learning rate at the peak of the cycle; the source writes it `max_lr` for the boundary of the cycle.
> - $\eta_{\min}$ — the minimum learning rate at the ends of the cycle; the source writes it `base_lr`.

## Remarks

- The schedule family has two properties, `warmup` and `decay`. This entry records `warmup: yes` because each cycle raises the rate from its minimum to its maximum, as the entry of the [[One-cycle schedule]] does for a single cycle. `decay` is left out: the family's values list how the rate falls after the warmup — constant, step, linear, cosine and the rest — and describe a rule that goes down once over the run, while a cyclic rate returns to its minimum at the end of every cycle and rises again; no single value names that shape, and filling one in would state a shape the source does not use.
- The formula above writes the base policy of Section 3.1 — the `triangular` window repeated over the run — in the wiki's notation; the source's own Torch7 code of Section 3.1 computes the rate as $\eta_{\min} + (\eta_{\max} - \eta_{\min})\max(0, 1 - |x|)$ with $x = (t \bmod 2T)/T - 1$, which the formula above rewrites without the modulo, and the two variants `triangular2` and `exp_range` modify the factor $\eta_{\max} - \eta_{\min}$ and the bounds rather than the window (Section 3.1). The Caffe code of Appendix A applies the same triangular factor to the sawtooth of one half-cycle rather than of a whole cycle; [[One-cycle schedule]] records both formulas.
- The bounds come from a practical rule rather than from the data alone: the LR range test — one short run in which the rate rises linearly while the accuracy is plotted against it — takes the rate where the accuracy starts to increase and the rate where it becomes ragged or falls, and alternatively sets `base_lr` to a third or a quarter of the largest converging rate (Section 3.3). The cycle length is set to 2 to 10 times the number of iterations in an epoch, and the source recommends stopping at the end of a cycle, where the rate is at its minimum and the accuracy peaks (Section 3.2).
- The evidence is empirical: on CIFAR-10 with the Caffe architecture the `triangular2` policy reaches the 81.4% test accuracy of the fixed-rate baseline in 25,000 iterations against 70,000, and a `decay` policy that only lowers the rate reaches 78.5%, which the source reads as evidence that both raising and lowering the rate are essential to the benefit (Section 4.1.1, Table 1); the paper proves nothing about the schedule, and its account of why cyclic rates work — traversing saddle-point plateaus faster — is an intuitive argument (Section 3.1).
