---
type: assumption
summary: "The first layer starts with independent standard normal weights and is trained on the squared loss with one fresh example for each step, and after each step the whole matrix is rescaled to its initial norm."
axis: [initialization, algorithm]
source: "[[zhou2026mesoscopic]]"
locator: "Section II.1, Eq. (3)"
uses: ["[[Squared loss]]"]
implies: ["[[One-pass SGD]]"]
review: draft
---

The first-layer matrix $W \in \mathbb{R}^{m \times d}$ starts with independent standard normal entries. Let $W_t$ be its value after $t$ steps. At each step one fresh example $(x, y)$ gives a gradient step on the squared error, and the matrix is then rescaled to $\lVert W \rVert_{\mathrm{F}}^2 = m d$:

$$W_{t+1} = \sqrt{md}\; \frac{W_t - \eta \nabla_W (f(x; W_t) - y)^2}{\lVert W_t - \eta \nabla_W (f(x; W_t) - y)^2 \rVert_{\mathrm{F}}}.$$

```quote
We train the student by one-pass (“online”) stochastic gradient descent (SGD): at each step $t$, we compute the gradient of the square loss on a single fresh sample [...] We hence impose a global spherical constraint on the student weight matrix, $\|{\mathbf{W}}(t)\|_{\rm F}^{2}=kd$. This constraint fixes the average squared norm of the hidden-neuron weights, but does not constrain each hidden neuron separately.
```

> [!notation]
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm.

## Remarks

- The number of steps equals the number of examples.
- [[Spherical online SGD]] fixes the norm of one weight vector. Here only the average over the neurons is fixed.
