---
type: assumption
summary: "The initial weights and the teacher weights do not depend on the inputs, and the empirical distribution of their pairs of coordinates converges to a law with exponential moments."
axis: [initialization, target]
source: "[[fan2026highdimensional]]"
locator: "Assumption 2.2(c)"
review: draft
---

The number of trained weight vectors and of teacher vectors is fixed. For each input coordinate, take the weights of all these vectors at this coordinate, scaled so that they are of order one. As the dimension grows, the empirical distribution of these tuples converges, together with all its moments, to a fixed law that has a finite moment generating function near zero. The empirical distribution of the label noise over the examples converges in the same sense. The start, the teacher and the label noise are independent of the inputs, or fixed.

```quote
allows a correlation between $\theta^{0}$ and $\theta^{*}$ in the limiting law, and thus encompasses settings of “warm” initializations $\bm{\theta}^{0}$ having non-zero initial overlap with $\bm{\theta}^{*}$.
```

## Remarks

- Independent uniform draws of the start and of the teacher from the sphere of radius $\sqrt d$ meet the condition with a standard Gaussian limit law.
