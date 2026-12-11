---
type: definition
kind: object
summary: The first-order Taylor expansion of a network in its parameters at initialization, a model that is affine in the parameter displacement.
axis: [architecture, initialization]
source: "[[lee2019wide]]"
locator: "Section 2.2, Equation (5)"
review: draft
---

Let a network compute $f(x; \theta)$ with parameters $\theta \in \mathbb{R}^p$, initialized at $\theta_0$. The **linearized network** at $\theta_0$ is the model

$$q_t(x) = f(x; \theta_0) + \nabla_\theta f(x; \theta_0)^\top \bigl(\theta_t - \theta_0\bigr),$$

whose parameters are those of the network, and whose output is affine in the displacement $\theta_t - \theta_0$ of the parameters from their initialization. It agrees with the network at initialization, $q_0(x) = f(x; \theta_0)$, and its gradient with respect to the parameters is the gradient of the network at initialization, $\nabla_\theta q_t(x) = \nabla_\theta f(x; \theta_0)$, at every time.

```quote
We consider the training dynamics of the linearized network. Specifically, we replace the outputs of the neural network by their first order Taylor expansion, [...] where $\omega_{t}\equiv\theta_{t}-\theta_{0}$ is the change in the parameters from their initial values. Note that $f^{\textrm{lin}}_{t}$ is the sum of two terms: the first term is the initial output of the network, which remains unchanged during training, and the second term captures the change to the initial value during training.
```

> [!notation]
> - $q_t$ — the output at time $t$ of the first-order Taylor expansion of the network around its initialization; the source writes it `f^{\mathrm{lin}}_t`.
> - $q_0$ — the output of the linearized network at initialization, which is the output of the network, $f(x; \theta_0)$.

## Remarks

- The model is linear in the change of the parameters, $\theta_t - \theta_0$ — affine in the parameters, since the output at initialization is a constant term — and not usually in the inputs. The input enters through the output $f(x; \theta_0)$ and through the gradient $\nabla_\theta f(x; \theta_0)$, both evaluated at the same initialization. The source makes this contrast with deep linear networks, which are linear in their inputs and not in their parameters (Section 1.1).
- The second term is linear in the parameter displacement, so the linearized network is a linear model in the features $\nabla_\theta f(x; \theta_0)$. The source calls its dynamics a random features method whose features are the gradients of the model with respect to its weights (Section 2.4).
- A linearized network is fixed by the network and by the initialization at which the expansion is taken: a different initialization gives a different model.