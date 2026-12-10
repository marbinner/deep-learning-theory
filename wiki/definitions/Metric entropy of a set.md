---
type: definition
kind: quantity
summary: The logarithm of the covering number of a set at a given scale, the measure of the complexity of the set that enters the entropy integral.
source: "[[zhang2026empirical]]"
locator: "Section 3.2"
review: draft
---

The **metric entropy** of a set $\mathcal{K}$ in a pseudo-metric space with distance $\rho$, at scale $\varepsilon > 0$, is the logarithm of its [[Covering number of a set|covering number]],

$$\log N(\mathcal{K}, \rho, \varepsilon),$$

with the convention that it is zero when the covering number is at most one or infinite.

```quote
We then define the metric entropy as the logarithm of the covering number, with appropriate handling of edge cases:
```

## Remarks

- The source writes the covering number as `N(ε, s, d)` and takes the natural logarithm, as this note does. A base-two logarithm differs by a constant factor, which the absolute constant of an entropy bound absorbs.
- The metric entropy is a function of the set and the scale alone. It does not depend on a distribution over the set, and a bound on it is a statement about the complexity of a class before any sample is drawn.
- The metric entropy is the quantity that appears under the square root in Dudley's entropy integral ([[Dudley's integral inequality]]).
