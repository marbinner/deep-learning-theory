---
type: assumption
summary: For every input, the output of the network is locally Lipschitz in the parameters and admits a chain rule.
axis: architecture
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumption (A1)"
uses: ["[[Homogeneous network]]"]
review: draft
---

For every fixed input $x$, the output $\Phi(\,\cdot\,; x)$ of the network is locally Lipschitz as a function of the parameters and admits a chain rule: along every absolutely continuous path of the parameters, the derivative of the output along the path is, at almost every time, the inner product of the velocity of the path with any element of Clarke's subdifferential of the output.

```quote
(A1). (Regularity). For any fixed ${\bm{x}}$, $\Phi(\,\cdot\,;{\bm{x}})$ is locally Lipschitz and admits a chain rule; [...] (A1) is a technical assumption about the regularity of the network output. As shown in (Davis et al., 2020), the output of almost every neural network admits a chain rule (as long as the neural network is composed by definable pieces in an o-minimal structure, e.g., ReLU, sigmoid, LeakyReLU).
```

## Remarks

- The source notes that the output of almost every network admits a chain rule, networks with ReLU, sigmoid and leaky ReLU activations among them.
- The condition is what lets [[Gradient flow (definition)|gradient flow]] be followed on a network that is not differentiable everywhere.
