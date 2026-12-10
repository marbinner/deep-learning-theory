---
type: assumption
summary: K-FAC is run with its momentum technique and with a mini-batch that grows exponentially from 1000 to the size of the training set at iteration 500.
axis: algorithm
source: "[[martens2015optimizing]]"
locator: "Section 7 and Section 13"
review: draft
---

[[Kronecker-factored approximate curvature|K-FAC]] is run with the momentum technique of Section 7, in which the update is a combination of the current update and the final update of the previous iteration with coefficients chosen to minimize the local quadratic model, and with an exponentially increasing mini-batch: the batch size at iteration $t$ is

$$B_t = \min\left(B_1 \exp\left(\frac{t-1}{\tau}\right),\, n\right),$$

where $B_1 = 1000$ and $\tau$ is chosen so that $B_{500} = n$.

```quote
A natural way of adding momentum to K-FAC, and one which we have found works well in practice, is to take the update to be $\delta=\alpha\Delta+\mu\delta_{0}$, where $\delta_{0}$ is the final update computed at the previous iteration, and where $\alpha$ and $\mu$ are chosen to minimize $M(\delta)$.

[...]

To this end we designed an exponentially increasing schedule for $m$, given by $m_{k}=\min(m_{1}\exp((k-1)/b),|S|)$, where $k$ is the current iteration, $m_{1}=1000$, and where $b$ is chosen so that $m_{500}=|S|$.
```

> [!notation]
> - $\tau$ — the time scale of the mini-batch schedule: the batch size is multiplied by $\mathrm{e}$ every $\tau$ iterations, in $B_t = \min(B_1 \exp((t-1)/\tau), n)$.

## Remarks

- The source writes the batch size as `m`, the size of the training set as `|S|`, the iteration as `k` and the schedule's time scale as `b`; the wiki writes $B$, $n$, $t$ and $\tau$.
- The source says that for other problems with larger training sets a more slowly increasing schedule, or one that stops increasing before the batch reaches the training-set size, may be more appropriate.
- Without the momentum technique K-FAC was not significantly faster than the baseline, so the assumption records the combination that the experiment measures.