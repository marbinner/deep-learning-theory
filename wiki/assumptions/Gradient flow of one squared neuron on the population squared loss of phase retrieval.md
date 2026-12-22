---
type: assumption
summary: "The model is the square of one linear function of the input, and its weight vector follows gradient flow on the expected squared error, without a constraint on its norm."
axis: [architecture, algorithm]
source: "[[braun2025fast]]"
locator: "Section 2"
uses: ["[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Phase retrieval (definition)]]"]
models: ["[[Phase retrieval]]"]
review: draft
---

The model is $f(x; \theta) = \langle x, \theta \rangle^2$ with one weight vector $\theta \in \mathbb{R}^d$. The weights follow [[Gradient flow (definition)|gradient flow]] on the population squared error,

$$\frac{\mathrm{d} \theta_t}{\mathrm{d}t} = -\nabla_\theta\, \mathbb{E}\bigl(\langle x, \theta_t \rangle^2 - \langle x, \theta^\star \rangle^2\bigr)^2 .$$

The norm of $\theta_t$ is free.

```quote
We consider estimators of the form $\langle x,w\rangle^{2}$ for $w\in\mathbb{R}^{d}$ and the population loss used to train our model [...] Its evolution follows the gradient flow dynamics $$\dot{w}(t)\;=\;-\,\nabla_{w}\mathcal{L}(w(t))$$ which can be viewed as the continuous-time counterpart of gradient descent.
```

## Remarks

- There is no sampling noise and no step size. The source simulates SGD with one fresh example for each step and reports that it behaves in a similar way, without a theorem (Appendix E).
