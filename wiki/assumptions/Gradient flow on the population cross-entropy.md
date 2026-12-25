---
type: assumption
summary: The parameters follow gradient flow on the expected cross-entropy over the data distribution, so there is no sampling noise and no step size.
axis: algorithm
source: "[[tsiolis2026sgd]]"
locator: "Section 2, Eq. (2.1)"
uses: ["[[Gradient flow (definition)]]", "[[Cross-entropy loss]]"]
implies: ["[[Gradient flow on the population loss]]"]
review: draft
---

The parameters follow [[Gradient flow (definition)|gradient flow]] on the population risk $R(\theta) = \mathbb{E}_{(x,y) \sim \mathcal{D}}\, \ell(f(x; \theta), y)$ of the [[Cross-entropy loss|cross-entropy loss]]:

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\nabla R(\theta_t).$$

```quote
As an important building block towards our later study of online SGD, we consider the learning dynamics under population gradient flow (GF):
```

## Remarks

- [[Population gradient method]] is the corresponding condition for the squared loss.
- With this condition the data enter only through their distribution. A time $t$ corresponds to $t/\eta$ steps of gradient descent with a small learning rate $\eta$.
