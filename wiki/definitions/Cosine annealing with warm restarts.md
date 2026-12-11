---
type: definition
kind: procedure
family: schedule
summary: The schedule that decays the learning rate along a cosine curve within each cycle and raises it back to its maximum at every restart, without resetting the parameters.
axis: algorithm
aliases: [Cosine annealing with restarts]
source: "[[loshchilov2017sgdr]]"
locator: "Section 3, Equation 5"
warmup: no
decay: cosine
variant-of: "[[Cosine decay]]"
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Cosine annealing with warm restarts** is the learning-rate schedule that runs training in cycles and, within the $k$-th cycle of $T_k$ epochs, sets the learning rate at step $t$ to

$$\eta_t = \eta_{\min} + \frac{1}{2}\,(\eta_{\max} - \eta_{\min})\left(1 + \cos\left(\frac{T_{\mathrm{cur}}}{T_k}\,\pi\right)\right),$$

where $T_{\mathrm{cur}}$ is the number of epochs since the last restart. Each cycle begins at $\eta_{\max}$ and ends at $\eta_{\min}$. A restart is not a fresh run: the parameters are not reset, and the rate is raised back to $\eta_{\max}$ with the last iterate of the previous cycle as its starting point — [[loshchilov2017sgdr]] call the restart warm for this reason. The cycle lengths are either a fixed $T_0$ epochs or are multiplied by a factor $T_{\mathrm{mult}}$ at every restart, and the source keeps $\eta_{\max}$ and $\eta_{\min}$ the same in every cycle.

```quote
In this work, we consider one of the simplest warm restart approaches. We simulate a new warm-started run / restart of SGD once $T_{i}$ epochs are performed, where $i$ is the index of the run. Importantly, the restarts are not performed from scratch but emulated by increasing the learning rate $\eta_{t}$ while the old value of $\textit{{x}}_{t}$ is used as an initial solution. The amount of this increase controls to which extent the previously acquired information (e.g., momentum) is used.

Within the $i$-th run, we decay the learning rate with a cosine annealing for each batch as follows:

$\displaystyle\eta_{t}=\eta^{i}_{min}+\frac{1}{2}(\eta^{i}_{max}-\eta^{i}_{min})(1+\cos({\frac{T_{cur}}{T_{i}}\pi)}),$

where $\eta^{i}_{min}$ and $\eta^{i}_{max}$ are ranges for the learning rate, and
$T_{cur}$ accounts for how many epochs have been performed since the last restart.
```

> [!notation]
> - $T$ — the length in epochs of a cycle; $T_k$ is the length of the $k$-th cycle, whose index runs from $0$, and $T_0$ that of the first.
> - $\eta_{\max}$ — the learning rate at the start of a cycle, the maximum of the cosine; the source writes it `η_max`.
> - $\eta_{\min}$ — the learning rate at the end of a cycle, the minimum of the cosine; the source writes it `η_min`.
> - $T_{\mathrm{cur}}$ — the number of epochs performed since the last restart; the source writes it `T_cur`.
> - $T_{\mathrm{mult}}$ — the factor by which the cycle length is multiplied at every restart; the source writes it `T_mult`.

## Remarks

- The learning rate does not rise at the start of training: the first cycle begins at $\eta_{\max}$ and decays, which is why the entry records `warmup: no`. A warm restart raises the rate at the end of a cycle, not at the start of the run; the source calls it warm because the new cycle starts from parameters that have already been trained.
- The source counts $T_{\mathrm{cur}}$ in epochs and updates it at every batch iteration, so that it takes values such as 0.1 and 0.2 (Section 3). The formula above indexes the step by the wiki's $t$ and leaves that update rule as the source states it.
- The source writes `T_i` for the length of the $i$-th run and `T_0` for the first cycle; the note writes $T_k$ because $i$ is the wiki's index over training examples.
- After the first cycle the source recommends the solution at the end of the last cycle, at $\eta_{\min}$, rather than the last iterate, because a restart often worsens performance for a while (Section 3). The option to multiply the cycle length at every restart is meant to reach a good test error as soon as possible (Section 4.2).
- This is the schedule of [[Cosine decay]] with the decay restarted at intervals, so the entry names the decay as the one it changes.
