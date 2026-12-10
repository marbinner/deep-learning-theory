---
type: assumption
summary: The activation of the network is a Lipschitz continuous function of its argument.
axis: architecture
source: "[[na2025curse]]"
locator: "Section 1 and Section 4"
review: draft
---

The activation $\varphi$ of the network is Lipschitz continuous: there is a constant, the Lipschitz constant of the activation, such that the difference of its values at two points is at most that constant times the distance between them. The statement that uses the assumption fixes the network whose units carry this activation; the assumption itself says nothing about the width or the depth.

```quote
While most commonly used activation functions, such as the rectified linear unit (ReLU), Gaussian-error linear unit (GELU), Sigmoid, Tanh, Swish, and Sinusoid, are Lipschitz continuous, a growing body of research has focused on activation functions that do not possess this property. [...] In Theorem 4.3, we analyze the case of Lipschitz continuous activation functions and allow infinite-width shallow network training.
```

## Remarks

- The source writes the activation as `\sigma`; here it is $\varphi$, the wiki's symbol for the activation.
- The assumption is on the activation alone. A [[Two-layer network (definition)|two-layer network]] of any width with this activation meets it. The source treats separately, in Theorem 4.4, a locally Lipschitz activation whose Lipschitz constant on $[-x,x]$ grows at most as a fixed power of $x$; that activation meets this assumption only when the power is zero, and the source says so.
- The ReLU is Lipschitz continuous and meets the assumption; a quadratic activation does not, and the source treats that case separately.
