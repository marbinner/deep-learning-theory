---
type: definition
kind: procedure
family: schedule
summary: The learning-rate schedule that runs training in cycles, decays the rate along a cosine from a maximum to a minimum within each cycle, and raises the rate again at every cycle end, restarting the run without resetting its parameters.
axis: algorithm
source: "[[loshchilov2017sgdr]]"
locator: "Section 3, Equation 5"
warmup: no
decay: cosine
variant-of: "[[Cosine decay]]"
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**SGDR** is the learning-rate schedule of [[loshchilov2017sgdr]]: training runs in cycles, the $k$-th of length $T_k$ epochs; within the $k$-th cycle the learning rate at step $t$ is set by the [[Cosine decay|cosine decay]]

$$\eta_t = \eta_{\min} + \frac{1}{2}\,(\eta_{\max} - \eta_{\min})\left(1 + \cos\left(\frac{T_{\mathrm{cur}}}{T_k}\,\pi\right)\right),$$

with $T_{\mathrm{cur}}$ the number of epochs performed since the last restart, so that each cycle begins at $\eta_{\max}$ and ends at $\eta_{\min}$. The restart is not a fresh run: the parameters are not reset, and the run is restarted "by increasing the learning rate $\eta_t$ while the old value" of the parameters is kept as the starting point — the source's warm start: it calls the run it simulates a "warm-started run" and the increase a "warm restart" — and the amount of the increase controls how much of the previously acquired information, such as momentum, is used. The cycle lengths either stay fixed ($T_{\mathrm{mult}} = 1$) or are multiplied by a factor $T_{\mathrm{mult}}$ at every restart, starting from an initially small $T_0$ — an option the source suggests to improve the anytime performance, the accuracy at any point of the run — and the source keeps $\eta_{\max}$ and $\eta_{\min}$ the same in every cycle. The scheme is what the source proposes as "a simple warm restart technique for [[Stochastic gradient descent (definition)|stochastic gradient descent]] to improve its anytime performance when training deep neural networks".

```quote
In this paper, we propose a simple warm restart technique for stochastic gradient descent to improve its anytime performance when training deep neural networks. [...] In this work, we consider one of the simplest warm restart approaches. We simulate a new warm-started run / restart of SGD once $T_{i}$ epochs are performed, where $i$ is the index of the run. Importantly, the restarts are not performed from scratch but emulated by increasing the learning rate $\eta_{t}$ while the old value of $\textit{{x}}_{t}$ is used as an initial solution. The amount of this increase controls to which extent the previously acquired information (e.g., momentum) is used.
```

> [!notation]
> - $T$ — the length in epochs of a cycle; $T_k$ is the length of the $k$-th cycle, whose index runs from $0$, and $T_0$ that of the first; the source writes them `T_i` and `T_0`.
> - $\eta_{\max}$ — the learning rate at the start of a cycle, the maximum of the cosine; the source writes it `η_max`.
> - $\eta_{\min}$ — the learning rate at the end of a cycle, the minimum of the cosine; the source writes it `η_min`.
> - $T_{\mathrm{cur}}$ — the number of epochs performed since the last restart; the source writes it `T_cur`.
> - $T_{\mathrm{mult}}$ — the factor by which the cycle length is multiplied at every restart; the source writes it `T_mult`.

## Remarks

- The learning rate does not rise at the start of training: the first cycle begins at $\eta_{\max}$ and decays, which is why the entry records `warmup: no`. A restart raises the rate again at the end of a cycle, not at the start of the run; the source names the restart warm because the run it simulates is a warm-started one, from parameters that have already been trained.
- The wiki holds this schedule under a second name, [[Cosine annealing with warm restarts]], with the same source and the same quote: the two entries describe one scheme, and the paper names it "SGDR" — "Stochastic Gradient Descent with warm restarts" — and says nothing else by that name; the phrase "cosine annealing with warm restarts" is the wiki's, and the only other names it records are Huang et al.'s, "cyclical learning rate schedule and cosine annealing cycles" (Section 4.3). The entry records the decay as the one it changes, as [[Cosine annealing with warm restarts]] does.
- The source counts epochs and updates $T_{\mathrm{cur}}$ at every batch iteration, so that it takes values such as 0.1 and 0.2 (Section 3); the formula above indexes the step by the wiki's $t$ and leaves that counting as the source states it.
- After the first cycle the source recommends, rather than the last iterate, the solution at the end of the last cycle, at $\eta_{\min}$, because the restarts often worsen performance for a while (Section 3); no separate validation set is needed for this recommendation.
- The scheme is a schedule for stochastic gradient descent, not an optimizer of its own: the source runs it with [[Stochastic gradient descent with momentum|SGD with momentum]] (Equations 3 and 4), and the momentum is the "previously acquired information" the restart reuses. It records no state of its own.
- The purpose of the schedule is stated as the anytime performance: with doubling cycle lengths ($T_0 = 1$ or $10$, $T_{\mathrm{mult}} = 2$) the source reports test errors around 4% on CIFAR-10 and around 20% on CIFAR-100 reached 2 to 4 times faster than with the default schedule of Zagoruyko and Komodakis (Section 4.2). Even without any restart the cosine decay alone is competitive with the default schedule (Section 5). The source states that it does not claim any effect related to multi-modality (Section 5); it states the purpose of the warm restarts as the anytime performance, and gives no account of a mechanism behind them.
