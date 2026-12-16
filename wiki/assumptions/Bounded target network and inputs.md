---
type: assumption
summary: The inputs have norm at most one, and the target is a bias-free ReLU network with bounded weights.
source: "[[malach2020proving]]"
locator: "Section 1.2 and Theorem 2.1"
assumes: ["[[Inputs in the unit ball]]", "[[ReLU target network with bounded weights]]"]
review: draft
---

The assumption consists of two conditions:

- the inputs are [[inputs in the unit ball]];
- the target is a [[ReLU target network with bounded weights]].

```quote
We introduce some notations that will be used in the sequel. We denote by $\mathcal{X}=\{x\in\mathbb{R}^{d}~:~\|x\|_{2}\leq 1\}$ [...] Let $F$ be some target network of depth $l$ such that for every $i\in[l]$ we have $\|W^{F(i)}\|_{2}\leq 1$,$\|W^{F(i)}\|_{\max}\leq\frac{1}{\sqrt{n_{in}}}$ (where $n_{in}=d$ for $i=1$ and $n_{in}=n$ for $i>1$).
```

## Remarks

The network that is pruned has conditions of its own, which a result names beside these: its architecture, its initialization, its depth and its width.
