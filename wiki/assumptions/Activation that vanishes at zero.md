---
type: assumption
summary: The activation takes the value zero at zero, so a hidden unit without incoming weights and bias gives no output.
axis: architecture
source: "[[chen2023stochastic]]"
locator: "Proposition 3.1"
review: draft
---

The activation $\varphi$ of the network satisfies $\varphi(0)=0$.

```quote
Most modern neural network architectures employ origin-passing activation functions, which includes linear, hyperbolic tangent, Rectified Linear Unit (ReLU) [34], Leaky ReLU [35], Exponential Linear Unit (ELU) [36], Swish [37], Sigmoid Linear Unit (SiLU), and Gaussian Error Linear Unit (GELU) [38].
```

## Remarks

- The logistic sigmoid and softplus do not meet the condition.
- Stronger conditions in this wiki are [[Activation is Lipschitz and vanishes at zero]], [[Smooth activation that vanishes at zero with three bounded derivatives]] and [[Activation vanishing at zero with nonzero slope]].
