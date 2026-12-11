---
type: definition
kind: procedure
family: schedule
axis: algorithm
aliases: [Cosine annealing, Cosine schedule, Cosine decay schedule]
summary: The rule that decays the learning rate along a cosine curve from a maximum to a minimum over a set number of steps, the decay that the pre-training runs of Hoffmann et al. 2022 use.
source: "[[loshchilov2017sgdr]]"
locator: "Section 3, Equation 5"
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Cosine decay** is the rule that, over a run of $T$ steps from a maximum learning rate $\eta_{\max}$ to a minimum $\eta_{\min}$, sets the learning rate at step $t$ to

$$\eta_t = \eta_{\min} + \frac{1}{2}\,(\eta_{\max} - \eta_{\min})\left(1 + \cos\left(\frac{t}{T}\,\pi\right)\right),$$

so that it starts at $\eta_{\max}$ and falls along the cosine, fastest around the middle of the run: its derivative is proportional to $-\sin(\pi t/T)$, so it is zero at both ends of the cycle — the rate stands flat at $\eta_{\max}$ and reaches $\eta_{\min}$ flatly — and largest in magnitude at the middle. [[loshchilov2017sgdr]] introduced it as the decay inside each cycle of a schedule with warm restarts, where $t$ counts steps since the last restart (the source's `T_cur` counts epochs and is updated at each batch); the large-language-model pre-training runs of [[hoffmann2022training]] use a single cosine cycle whose length matches the number of training steps, and [[devlin2019bert]] use a linear decay after warmup. [[xiong2020layer]] list the linear decay, the inverse square-root decay and forced decay among the "classical learning rate schedulers" that follow the warmup stage.

```quote
Within the $i$-th run, we decay the learning rate with a cosine annealing for each batch as follows:

$\displaystyle\eta_{t}=\eta^{i}_{min}+\frac{1}{2}(\eta^{i}_{max}-\eta^{i}_{min})(1+\cos({\frac{T_{cur}}{T_{i}}\pi)}),$

where $\eta^{i}_{min}$ and $\eta^{i}_{max}$ are ranges for the learning rate, and $T_{cur}$ accounts for how many epochs have been performed since the last restart.
```

> [!notation]
> - $T$ — the number of epochs of one cosine cycle in the source (the note's formula counts steps); the source writes it `T_i` for the length of the $i$-th run.
> - $\eta_{\min}$ — the learning rate at the end of the cycle; the source writes it `η_min`.

## Remarks

- The source counts epochs and updates the rate at each batch; the formula above counts steps, which is how the pre-training runs of [[hoffmann2022training]] use it.
- The derivative $-\frac{\pi}{2T}(\eta_{\max}-\eta_{\min})\sin(\pi t/T)$ is zero at both ends of the cycle and largest in magnitude at its middle, so the last steps change the rate little; [[loshchilov2017sgdr]] show the decay for cycle lengths of 50, 100 and 200 epochs (Figure 1).
- [[loshchilov2017sgdr]] pair the decay with [[Cosine annealing with warm restarts|warm restarts]], which raise the rate again at the end of each cycle; the pre-training runs above use a single cycle with no restart.
- The cycle length matters when it is set wrong: [[hoffmann2022training]] find that a cycle length more than 25% longer than the number of training steps causes clear drops in performance (Appendix B, Figure A1).