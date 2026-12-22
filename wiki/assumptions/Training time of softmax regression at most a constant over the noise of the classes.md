---
type: assumption
summary: "A linear softmax classifier on noisy class means is followed up to a training time of a constant divided by the size of the noise around the class means, and nothing is said about later times."
axis: regime
source: "[[tsiolis2026sgd]]"
locator: "Section 2.2 and Theorem 2.6"
review: draft
---

The training time satisfies $t \le c_\star/\sigma$, where $\sigma$ is the size of the noise around the class means and $c_\star$ is a constant. For SGD the time is the learning rate times the number of steps.

```quote
classes are recovered at hitting times $t_{i}\asymp(\log K)/\pi_{i}$, and the risk follows the same three-phase trajectory as in Proposition 2.3 up to the time horizon $T\asymp 1/\sigma$, beyond which our perturbative bounds no longer provide a sharp characterization.
```

> [!notation]
> - $c_\star$ — a positive constant that does not depend on the noise.

## Remarks

- The limit is one of the proof: the weights grow at most in proportion to $t$, and the noise is a small perturbation as long as $\sigma t$ is small.
- The class means have unit norm, so $1/\sigma$ is a signal-to-noise ratio.
