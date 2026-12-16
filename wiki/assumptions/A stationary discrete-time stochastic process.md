---
type: assumption
summary: "The data-generating process is a discrete-valued, discrete-time stationary stochastic process on a countable alphabet."
axis: data
source: "[[shalizi2001computational]]"
locator: "Section III.1"
review: draft
---

The process generating the observations is a discrete-time, discrete-valued stationary stochastic process $(Z_\tau)_{\tau\in\mathbb{Z}}$ on a countable alphabet; its joint law is shift-invariant in time.

```quote
We restrict ourselves to discrete-valued, discrete-time stationary stochastic processes. (See Sec. VII.2 for discussion of these assumptions.)
```

> [!notation]
> - $\mathbb{Z}$ — the integers, indexing the process in time.
> - $\tau$ — integer time index of the process.
> - $Z_\tau$ — the symbol observed at time $\tau$.

## Remarks

- The source says it makes this restriction for the development and discusses the assumptions in Section VII.2.
- The condition allows alphabets that are finite or countably infinite and does not assume a finite set of causal states ([[shalizi2001computational]], Definition 5).
