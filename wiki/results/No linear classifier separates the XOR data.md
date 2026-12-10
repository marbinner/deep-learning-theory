---
type: result
summary: No linear classifier separates the four points of the XOR function, so the XOR problem is linearly inseparable and no perceptron represents it.
rigor: proved
kind: proposition
provenance: published
source: "[[seilkhan2026comparing]]"
locator: "Section 2.1, 'Why a linear model cannot solve XOR'"
assumes: ["[[XOR data (definition)]]", "[[Perceptron (definition)]]"]
independent-of: [initialization, objective, algorithm, regime]
models: ["[[Perceptron]]"]
review: draft
---

On the [[XOR data (definition)|XOR data]], no linear classifier

$$\hat y(x) = \mathbf{1}[w^\top x + c > 0]$$

classifies all four points correctly. The XOR problem is therefore linearly inseparable, and no [[Perceptron (definition)|perceptron]] represents it.

```quote
Hence, no linear classifier can separate the XOR dataset, and the XOR problem is linearly inseparable, as originally observed by Minsky and Papert [6].
```

> [!notation]
> - $c$ — the bias of the linear classifier.

## Proof

Assume that a linear classifier classifies all four points. The point $(0,0)$ labelled $0$ gives $c \le 0$; the points $(1,0)$ and $(0,1)$ labelled $1$ give $w_1 > -c$ and $w_2 > -c$; and the point $(1,1)$ labelled $0$ gives $w_1 + w_2 \le -c$. If $c = 0$, then $w_1 > 0$ and $w_2 > 0$ contradict $w_1 + w_2 \le 0$. If $c < 0$, the first two constraints give $w_1 + w_2 > -2c > -c$, which contradicts $w_1 + w_2 \le -c$. No such classifier exists (Section 2.1, where the same argument is written with $c < 0$ throughout).
