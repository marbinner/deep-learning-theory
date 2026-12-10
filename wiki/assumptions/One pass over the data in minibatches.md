---
type: assumption
summary: Each training example is used once, and every step averages the gradient over a fresh minibatch of a fixed size.
axis: algorithm
source: "[[gurbuzbalaban2021heavy]]"
locator: "Section 3, the recursion (3.5)"
review: draft
---

Training makes one pass over the data: each example is used at most once, and no example is revisited. At step $t$ the parameters move by the average gradient over a minibatch of $B$ examples drawn independently of the past and of the parameters, so the minibatch of each step is fresh.

```quote
Here, for simplicity, we assume that we are in the one-pass regime (also called the streaming setting (Frostig et al., 2015; Jain et al., 2017; Gao et al., 2021)) where each sample is used only once without being recycled.
```

## Remarks

- The condition differs from [[One-pass SGD]], which moves by the gradient of a single example at every step: here a step averages over $B$ fresh examples. The one-pass property is the same, and a setup that meets [[One-pass SGD]] meets this one with $B=1$.
- A finite training set used for several epochs is a different setting, which the source names as an open direction; its theorems are for one pass.
