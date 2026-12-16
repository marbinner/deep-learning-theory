---
type: assumption
summary: "The representation model is linear with r outputs and r at least three: a weight matrix W and bias b map each input x to W x plus b."
axis: architecture
source: "[[xue2023which]]"
locator: "Section 3.3"
review: draft
---

The model is a linear map $f(x;\theta)=Wx+b$ with $r$ outputs, $r\ge 3$, weight matrix $W\in\mathbb{R}^{r\times d}$ and bias $b\in\mathbb{R}^r$.

```quote
We consider a linear model with $p$ outputs. The model has weights $\bm{W}\in\mathbbm{R}^{p\times d}$ and bias $\bm{b}\in\mathbbm{R}^{p}$ where $p\geq 3$. The function represented by the model is $f_{\bm{\Theta}}(\bm{x})=\bm{W}\bm{x}+\bm{b}$.
```

> [!notation]
> - $r$ — the output dimension of the linear model.

## Remarks

The source proves its class-collapse and feature-suppression theorems for this linear model and also reports empirical checks with nonlinear deep networks (Sections 4–5). The output-dimension bound of Theorem 5.1 is a separate regime condition.
