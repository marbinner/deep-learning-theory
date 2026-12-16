---
type: assumption
summary: The small parameter of the sharp-valley decomposition is taken to zero, the perturbative regime in which the central flow is the limit of gradient descent.
axis: regime
source: "[[berthier2026multiple]]"
locator: "Section 1 and Section 2"
review: draft
---

The small parameter $\varepsilon$ of [[Sharp valley loss with a vanishing perturbation|the sharp-valley decomposition]] is small compared with $1$, and the limit $\varepsilon\to0$ is the regime in which the source takes it: the rescaled iterates of [[Gradient descent (definition)|gradient descent]] converge to the central flow as $\varepsilon\to0$. The source calls this the perturbative regime and treats gradient descent as a singularly perturbed dynamical system in $\varepsilon$.

```quote
We propose a perturbative regime in which the central flow is the limit of gradient descent [...] in the limit $\varepsilon\to0$, the dynamics of gradient descent with learning rate $\eta$ converge to the gradient flow of $h$ constrained to the minimizers of $g$ of sharpness at most $2/\eta$. [...] it treats gradient descent as a singularly perturbed dynamical system in $\varepsilon$. [...] We assume that the loss function $f$ can be decomposed as $f(z)=g(z)+\varepsilon h(z)$, where $g$ defines a valley and $\varepsilon\ll 1$ is a small parameter.
```

## Remarks

- The source states the decomposition with $\varepsilon\ll1$ in Section 2 and takes the limit $\varepsilon\to0$ in the abstract and in the statements of Results 3.1, 3.2, 5.1 and 6.1; this condition names the regime both places set.
- The condition restricts the regime and says nothing about the loss beyond what [[Sharp valley loss with a vanishing perturbation]] assumes of it.