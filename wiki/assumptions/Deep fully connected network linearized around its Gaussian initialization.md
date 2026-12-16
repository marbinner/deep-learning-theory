---
type: assumption
summary: "A deep fully connected network has Gaussian weights with layer scaling sqrt(gamma over width), and its output is linearized around its initialization with the neural tangent random feature held fixed."
axis: [architecture, initialization]
source: "[[pezeshki2021gradient]]"
locator: "Section 3.1, Eqs. (1)–(3)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The model is an $L$-layer fully connected network whose weights are drawn from $\mathcal{N}(0,I)$ and whose hidden layer updates multiply by $\sqrt{\gamma/m_l}$; its output is approximated by the first-order Taylor expansion around the initialization, $\hat y(X,\theta)=\Phi_0\theta$, where $\Phi_0$ is the neural tangent random feature matrix at initialization and is held fixed during training.

```quote
Also let $\hat{\mathbf{y}}(\mathbf{X}):=f^{(L)}(\mathbf{X}):\mathbb{R}^{n\times d}\rightarrow\mathbb{R}^{n}$ represent the logits of an L-layer fully-connected neural network
[...]
In the NTK regime Jacot et al., (2018), in the limit of infinite width, the output of the neural network can be approximated as a linear function of its parameters governed by the neural tangent random feature (NTRF) matrix
[...]
In the wide-width regime, the NTRF changes very little during training Lee et al., (2019), and the output of the neural network can be approximated by a first order Taylor expansion around the initialization parameters.
```

> [!notation]
> - $\gamma$ — the scaling factor that preserves activation norms at initialization.
> - $\Phi_0$ — the neural tangent random feature matrix at initialization.
> - $\hat y$ — the vector of network logits.

## Remarks

The source combines this linearization with an infinite-width limit, binary classification and the reduction to two features as its three key assumptions of Section 3; the first is this condition, the other two are separate conditions. The linearization is used across Section 3 and the finite-width experiments of Section 4 test the consequences beyond it.
