---
type: assumption
summary: The two weight moments of a unit are proposed to be zero and one at initialization, in expectation over the Gaussian draw; the source's theorems hold for weight vectors whose moments lie in the intervals their statements name.
axis: initialization
source: "[[klambauer2017self]]"
locator: "Section 2, Constructing Self-Normalizing Neural Networks; Initialization"
review: draft
---

The source proposes that at initialization the two weight moments of every unit of the layer above be

$$\omega_{\mathrm{w}} := \sum_{j} w_j = 0 \qquad\text{and}\qquad \tau_{\mathrm{w}} := \sum_{j} w_j^2 = 1 ,$$

and says that it initializes a self-normalizing network so that these two constraints hold **in expectation**: it draws each weight from a distribution of mean zero and variance $1/n$. It says that during learning the assumptions on the weight vector will be violated, and that it proves the self-normalizing property even for weight vectors that are not normalized. Its Theorem 1 covers weight moments in $[-0.1, 0.1]$ and $[0.95, 1.1]$, and treats the two values exactly, and its Theorems 2 and 3 cover wider intervals; all three cover the two values.

```quote
For the weight initialization, we
propose $\omega=0$ and $\tau=1$ for all units in the higher layer.
The next paragraphs will show the advantages of this initialization.
Of course, during learning these assumptions on the weight vector will
be violated. However, we can prove the self-normalizing property
even for weight vectors that are not normalized, therefore, the
self-normalizing property can be kept during learning and weight changes.
```

> [!notation]
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

## Remarks

- The condition is the initialization the source proposes, and the source states it as a proposal with the two constraints fulfilled in expectation, not as an equality that every weight vector satisfies.
- It is the initialization the fixed point of [[Self-normalizing network activation]] is stated at. The source's Theorem 1 covers weight vectors whose moments lie near these two values, and its Theorems 2 and 3 cover wider intervals.
- On the distribution of the weights the source says only that it draws them from a Gaussian distribution with mean zero and variance $1/n$ per weight, and that uniform and truncated Gaussian distributions with these moments led to networks with similar behavior.
- The source writes the two moments as `omega` and `tau`, the sum of the weights and the sum of their squares; here they are $\omega_{\mathrm{w}}$ and $\tau_{\mathrm{w}}$, and $w$ is the weight vector of a unit as elsewhere in this wiki.