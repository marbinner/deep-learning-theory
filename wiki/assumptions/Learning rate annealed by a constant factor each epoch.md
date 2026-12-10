---
type: assumption
summary: The learning rate starts at its initial value and is multiplied by a constant factor below one at the end of every epoch, so the run trains fast early and converges late.
axis: algorithm
source: "[[achille2017critical]]"
locator: "Appendix A.1"
review: draft
---

The learning rate of the run starts at $\eta_0$ and is multiplied at the end of every epoch by a constant factor $\rho < 1$, so that the rate at epoch $e$ is

$$\eta_e = \rho^{\,e} \, \eta_0 .$$

```quote
The network is trained with SGD, with a batch size of 128, learning rate starting from 0.05 and decaying smoothly by a factor of .97 at each epoch.
```

> [!notation]
> - $\rho$ — the constant factor by which the learning rate is multiplied at the end of every epoch.
> - $e$ — the epoch index: the rate during epoch $e$ is the value above.

## Remarks

- The source runs its main experiments with $\rho = 0.97$ and $\eta_0 = 0.05$ for the All-CNN on CIFAR-10 (Appendix A.1 of [[achille2017critical]]); the condition is stated without the values, because the source reports the same critical-period behaviour with a constant learning rate (Figure 3 of the source).
- A condition on the algorithm alone: it says nothing about the data or the architecture, and a result that holds under an annealed rate and also under a constant one lists the part under `independent-of` rather than `assumes`.