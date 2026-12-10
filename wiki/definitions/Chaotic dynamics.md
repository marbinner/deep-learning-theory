---
type: definition
kind: property
summary: A property of a dynamical system whose trajectories do not settle but separate exponentially, so that its largest Lyapunov exponent is positive.
source: "[[kadmon2015transition]]"
locator: "Section IV"
review: draft
---

A dynamical system has **chaotic dynamics** when its activity does not settle to a fixed point or a periodic orbit and an infinitesimal perturbation of its state grows exponentially, so that its [[Largest Lyapunov exponent]] is positive. In a network, the state is the vector of local fields, and a chaotic state is asynchronous when the fluctuations of different units are weakly correlated and the correlations vanish as the number of units grows.

```quote
The chaotic state is an asynchronous state with stationary statistics, governed by the local-field autocorrelation functions [...] In the chaotic state, we expect the squared susceptibility to show an exponential divergence with time with a rate constant given by the largest Lyapunov exponent (LE).
```

## Remarks

- The property is about the dynamics of the network after it has reached its asymptotic state, not about a single transient. A network whose fixed point is unstable may settle into a limit cycle, which is not chaotic; the statements on this page locate the instability that the source identifies with the transition to asynchronous chaos.
