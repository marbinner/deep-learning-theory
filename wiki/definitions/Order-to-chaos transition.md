---
type: definition
kind: property
summary: The property of a random network that the correlation between two inputs has a stable fixed point at complete correlation in one range of weight and bias variances and an unstable one in another.
source: "[[schoenholz2017deep]]"
locator: "Section 2, Eq. (5)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A random network at initialization has an **order-to-chaos transition** when the map of the correlation between two inputs has a fixed point at complete correlation that is stable for one range of weight and bias variances and unstable for another, with a second stable fixed point below one in the second range. The two ranges are the ordered phase and the chaotic phase; the boundary between them is the [[Edge of chaos|edge of chaos]].

> [!notation]
> - $c^\star$ — the correlation to which the correlation of two inputs converges with depth.
> - $\chi_1$ — the stretch factor: the slope of the correlation map at complete correlation.

```quote
Examining eq. 4 it is clear that $c^{*}=1$ is a fixed point of the recurrence relation. To determine whether or not the $c^{*}=1$ is an attractive fixed point the quantity, [...] is introduced. Poole et al. (2016) note that the $c^{*}=1$ fixed point is stable if $\chi_{1}<1$ and is unstable otherwise. Thus, $\chi_{1}=1$ represents a critical line separating an ordered phase (in which $c^{*}=1$ and all inputs end up asymptotically correlated) and a chaotic phase (in which $c^{*}<1$ and all inputs end up asymptotically decorrelated).
```

## Remarks

- The property is a statement about the typical behaviour of an ensemble of random networks at large width, not about one trained network.
- The transition is in depth, not in time: it is a property of the correlation map from layer to layer. The page [[Chaos in recurrent networks]] states a transition in the activity of one network over time, which this note does not identify with this one.
- The source credits the transition to [[poole2016exponential]]; the passage above is its restatement in [[schoenholz2017deep]].
