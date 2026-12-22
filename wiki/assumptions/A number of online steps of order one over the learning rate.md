---
type: assumption
summary: "Training runs for a fixed constant divided by the learning rate many steps, so that time counted in learning rates stays bounded while the dimension grows."
axis: regime
source: "[[benarous2022highdimensional]]"
locator: "Section 2.2"
review: draft
---

The input dimension goes to infinity and training stops after $T/\eta$ steps, where $T$ is a constant that does not depend on the dimension. If the learning rate is of order $1/d$, this is a number of steps proportional to $d$, and with one fresh example for each step it is also a number of examples proportional to $d$.

```quote
Note that by construction of the scaling limit, the phase portrait of the ballistic limit only describes the evolution of summary statistics on length-scales that are order 1 and number of iterations that are order $1/\delta_{n}$.
```

> [!notation]
> - $T$ — the time horizon: the number of steps times the learning rate, held fixed as the dimension grows.

## Remarks

- A start whose overlap with a planted direction is of order $1/\sqrt d$ has overlap zero in this limit. If zero overlap is a fixed point of the limiting equation, the limit stays there for every $T$, and what the algorithm does after more than order $d$ steps is not covered.
