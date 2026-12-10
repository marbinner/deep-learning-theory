---
type: assumption
aliases: [Unit-interval loss, Loss in the unit interval]
summary: The loss of every example takes values between zero and one.
axis: objective
implies: ["[[Bounded loss on one example]]"]
source: "[[hardt2016train]]"
locator: "Theorem 3.12"
review: draft
---

For every example $(x,y)$ the loss takes values in the unit interval:

$$0 \le \ell\bigl(f(x;\theta), y\bigr) \le 1 \qquad \text{for every } \theta ,$$

so that the loss of one example is bounded and its scale is fixed. It is the bounded-loss condition with the bound set to one.

```quote
Assume that $f(\cdot;z)\in[0,1]$ is an $L$-Lipschitz and $\beta$-smooth loss
function for every $z.$
```

## Remarks

- The source writes the loss `f(·;z)`; the wiki writes $\ell(f(x;\theta), y)$.
- It is stronger than [[Bounded loss on one example]], which allows any bound on the interval: a loss in the unit interval is one such loss with the bound set to one.
- In the source the bound of one is used when the differing example has been selected at or before step $t_0$, so that the two runs may already differ: the loss of either run is then at most one, which is the worst case the proof allows for that event.