---
type: assumption
summary: "The labels are the values of a fixed single neuron applied to the inputs, with no label noise."
axis: target
source: "[[frei2020agnostic]]"
locator: "Section 1"
implies: ["[[Noiseless labels]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

For a fixed weight vector $v \in \mathbb{R}^d$ and the same activation $\varphi$ as the model, the labels satisfy

$$y_i = \varphi(v^\top x_i)$$

for every training input, with no noise added. The target is the function of one neuron evaluated at $v$.

```quote
The agnostic learning framework stands in contrast to the realizable PAC learning setting, where one assumes $\mathsf{OPT}=0$, so that there exists some $v$ such that the labels are given by $y=\sigma(v^{\top}x)$.
```

> [!notation]
> - $v$ — the weight vector of the target single neuron.

## Remarks

- The source writes the activation as `σ`; this wiki writes $\varphi$. The existence of $v$ in the source is in the realizable case, where the optimal population risk is zero.
- The source's results impose their own norm conditions on $v$: [[yehudai2020learning]] assumes $\lVert v \rVert = 1$ as a convention (Section 2), and [[frei2020agnostic]] takes $\lVert v \rVert \le 1$; the statements name them where they hold.
