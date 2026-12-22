---
type: assumption
summary: "With high probability the length of every weight vector of a two-layer network stays below a fixed constant during the whole run of SGD."
axis: trajectory
source: "[[arnaboldi2023highdimensional]]"
locator: "Assumption A1, Section 2"
review: draft
---

There is a constant that bounds the length of every weight vector of the network at every step of the run, with high probability.

```quote
On an event with high probability, the SGD iterates are bounded in the following sense: for some $K>0$, we have [...] This assumption can be easily checked on either the simulations or their deterministic approximations (see below), or otherwise enforced with a weight decay
```

## Remarks

- This is assumed about the run and not proved from the start and the data. The source says how one can check it.
- The size that matters is the variance of what a unit receives. For inputs with variance $1/d$ in each coordinate this is $\lVert w_j \rVert^2/d$, and the source uses the condition in the form that these numbers stay bounded (Section 3.4).
