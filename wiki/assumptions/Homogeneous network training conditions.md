---
type: assumption
summary: The conditions that the margin results for homogeneous networks share, namely homogeneity, the exponential loss and a training loss that falls below the separation threshold.
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumptions (A2)–(A4)"
assumes: ["[[Homogeneous network]]", "[[Exponential loss]]", "[[Training loss below the separation threshold]]"]
review: draft
---

The source proves its results for gradient flow and for gradient descent under three conditions that the two share.

- **(A2) Homogeneity.** The network $\Phi$ is a [[homogeneous network]] of some order $L > 0$.
- **(A3) Exponential loss.** The loss is the [[exponential loss]].
- **(A4) Separability.** At some time the training loss is below one: [[training loss below the separation threshold]].

## Remarks

- For gradient flow the source adds (A1), a [[locally Lipschitz network output with a chain rule]]. For gradient descent it adds (S1), a [[twice continuously differentiable network output]], and (S5), a [[small constant learning rate]].
- The source extends the results to losses with an exponential tail, to cross-entropy, and to multi-homogeneous networks. The conditions above are the ones under which it states the main theorem.
