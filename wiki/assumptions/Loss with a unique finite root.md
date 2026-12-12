---
type: assumption
summary: The loss on one example has a unique finite minimizer, as the squared loss does, so driving the loss to zero means fitting every example exactly.
axis: objective
source: "[[gunasekar2018characterizing]]"
locator: "Property 1"
review: draft
---

The loss $\ell(\hat y, y)$ on one example, for a prediction $\hat y$ and a label $y$, has a **unique finite root**: it is minimized at a unique finite value of $\hat y$, taken without loss of generality to be $\hat y = y$ with minimum value zero, and a sequence of predictions $\hat y_t$ drives the loss to zero if and only if $\hat y_t \to y$.

```quote
#### Property 1 ( Losses with a unique finite root ) .

For any $y$, a sequence $\{\widehat{y}_{t}\}_{t=1}^{\infty}$ minimizes $\ell(.,y)$, i.e., $\ell(\widehat{y}_{t},y)\overset{t\to\infty}{\longrightarrow}\inf_{\widehat{y}}\ell(\widehat{y},y)=0$ if and only if $\widehat{y}_{t}\overset{t\to\infty}{\longrightarrow}y$.
```

## Remarks

- The squared loss, the [[Huber loss]] and the truncated squared loss have a unique finite root; the logistic and exponential losses do not, for their infimum is attained only as the margin diverges.
- For realizable data with more features than samples, the set of global minima of the empirical loss is the same for every loss in the family, so the algorithm, not the loss, selects among them.