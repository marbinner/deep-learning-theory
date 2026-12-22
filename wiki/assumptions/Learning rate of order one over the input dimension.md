---
type: assumption
aliases: [Critical learning rate of online SGD in high dimension]
summary: "The learning rate times the input dimension tends to a constant, which may be zero, as the input dimension grows."
axis: algorithm
source: "[[gheissari2025universality]]"
locator: "Section 1.2"
review: draft
---

As the input dimension grows, the learning rate falls so that $\eta d$ tends to a constant $c_\eta \ge 0$.

```quote
In particular, we suppose that $\lim_{d\to\infty}d\delta$ exists and is some $c_{\textsc{lr}}\in[0,\infty)$. When $c_{\textsc{lr}}>0$, this means that order $d$ many samples are being used in the runtime of the SGD, putting us in the so-called “proportional asymptotic” regime.
```

> [!notation]
> - $c_\eta$ — the step-size constant: the limit of the learning rate times the input dimension.

## Remarks

- For $c_\eta > 0$ this is the critical scale of online SGD on problems with a fixed number of overlaps: the noise of single examples adds up to a change of order one in the squared norm of the weights during $O(d)$ steps. For $c_\eta = 0$ the overlaps follow gradient flow on the population risk ([[benarous2022highdimensional]], Section 2.1; [[gheissari2025universality]], Section 1.2.4).
- The scale depends on the normalization. Here one input has a norm of order $\sqrt d$ and the weights a norm of order one.
