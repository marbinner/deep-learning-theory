---
type: assumption
summary: "Near each minimum the probability density is close to a stationary distribution, while probability still flows out through the saddles."
axis: trajectory
source: "[[xie2021diffusion]]"
locator: "Section 3, Assumption 2"
review: draft
---

Near a minimum, the parameter distribution is approximately in equilibrium: it behaves like the stationary distribution restricted to the valley around that minimum, even though probability can still be transported out through a saddle point. The source calls this the quasi-equilibrium approximation.

```quote
#### Assumption 2 (Quasi-Equilibrium Approximation) .

The system is in quasi-equilibrium near minima.
```

## Remarks

- The source contrasts this with a full stationary assumption: quasi-equilibrium requires the density to be stationary near minima but allows probability to flow across saddles, which is the regime of slow escapes (Appendix B).
- [[xie2021diffusion]] lists it with its low-temperature approximation ([[Small noise scale|Assumption 3]]) among the assumptions of Kramers escape problems (Section 3). [[mori2022power]] uses [[Quasi-stationary distribution in the basin of a minimum|quasi-stationarity]] together with [[Escape is dominated by a most probable path through a saddle|the most probable escape path]] (Assumptions 4.3 and 4.4); the two sources pair the condition with different second assumptions.
