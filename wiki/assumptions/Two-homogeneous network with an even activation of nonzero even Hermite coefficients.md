---
type: assumption
summary: "A two-layer network that averages over its units an even activation of the direction of each weight vector, times the squared norm of the vector, where every even Hermite coefficient of the activation is nonzero."
axis: architecture
source: "[[zhou2026learning]]"
locator: "Eq. (2) and Assumption 1, Section 2"
review: draft
---

The network has one layer of trainable weight vectors $w_1, \dots, w_m \in \mathbb{R}^d$ and computes

$$f(x; \theta) = \frac{1}{m} \sum_{j=1}^{m} \lVert w_j \rVert^2 \, \varphi\!\left( \frac{w_j^\top x}{\lVert w_j \rVert} \right) .$$

The activation $\varphi$ is even. It is either the absolute value, or a smooth function with $\varphi(0) = 0$, bounded first and second derivatives, and Hermite coefficients that are nonzero at every even degree and fall fast enough for $\sum_k k^2 \hat\varphi_{2k}^2$ to be finite.

```quote
and satisfies one of the following conditions. Either $\sigma(x)=|x|$, or $\sigma$ is smooth with $\sigma(0)=0$, [...] This assumption is naturally obtained by symmetrizing activation $\phi$ by $\sigma(x)=\phi(x)+\phi(-x)$ and includes many commonly used activations: ReLU gives $\sigma(x)=|x|$; smooth ReLU-type activations such as GeLU Hendrycks and Gimpel (2016) and Swish Ramachandran et al. (2017) give smooth even activations after symmetrization.
```

> [!notation]
> - $\hat\varphi_k$ — the Hermite coefficient of degree $k$ of the activation.

## Remarks

- For the absolute value the network is a two-layer network in which the output weight of each unit equals the norm of its weight vector.
- A network with ReLU units is covered if the units start in pairs $w$ and $-w$, since each pair then acts as one unit with the absolute value as its activation.
