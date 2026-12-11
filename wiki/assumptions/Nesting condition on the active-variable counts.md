---
type: assumption
summary: No layer of the composition depends on more variables than the number of variables the layer below outputs, so that no deeper layer adds dimensions.
axis: target
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 3"
review: draft
---

The numbers of active variables of the composition satisfy the nesting condition of [[Target in a Holder ball of a composition class]]: no layer of the composition depends on more variables than the layer below it outputs, so no deeper layer adds dimensions.

```quote
Next we show that $\phi_{n}$ is a lower bound for the minimax estimation risk over the class $\mathcal{G}(q,\mathbf{d},\mathbf{t},\bm{\beta},K)$ in the interesting regime $t_{i}\leq\min(d_{0},\ldots,d_{i-1})$ for all $i.$ This means that no dimensions are added on deeper abstraction levels in the composition of functions.
```

## Remarks

- The condition is the regime in which the source states the minimax lower bound of [[The compositional minimax rate is a lower bound for every estimator]]; outside it the source says the minimax rate is hard to determine and another representation of the same function as a composition can give a faster rate (Section 3).
- The source writes the condition with its own letters `t_i` and `d_i`; the composition-class assumption writes the active-variable count as $u_i$, and this note takes that letter from it.