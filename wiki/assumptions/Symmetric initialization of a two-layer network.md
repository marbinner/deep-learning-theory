---
type: assumption
aliases: [Symmetric initialization of a nonlinear two-layer network]
summary: The output weights of a two-layer network come in pairs of opposite sign and the hidden weights in pairs of equal value, so the output of the network is zero at initialization.
axis: initialization
source: "[[damian2022neural]]"
locator: "Section 2.2"
review: draft
---

A [[Two-layer network (definition)|two-layer network]] of even width $m$ with activation $\varphi$ is initialized so that its output is zero on every input, $f(x;\theta_0) = 0$: the output weights come in pairs of opposite sign and the hidden weights and biases in pairs of equal value,

$$a_j = -a_{m-j}, \quad w_j = w_{m-j}, \quad b_j = b_{m-j}, \quad j = 1, \dots, m/2,$$

with the sign $a_j$ drawn from $\{-1, 1\}$ and the hidden weight $w_j$ from a centred Gaussian of covariance $I_d/d$.

```quote
where $m$ denotes the width of the network. We use a symmetric initialization, so that $f_{\theta_{0}}(x)=0$ [...] Explicitly, we will assume that $m$ is an even number and that [...] $a_{j}=-a_{m-j},\quad w_{j}=w_{m-j}\mbox{\quad and\quad}b_{j}=b_{m-j}\qquad\forall j\in[m/2].$ [...] $a_{j}\sim\quantity{-1,1},\quad w_{j}\sim N\quantity(0,\frac{1}{d} I_d)\mbox{\quad and\quad}b_{j}=0.$
```

## Remarks

- The symmetry makes the sum of the output weights zero, and with it the prediction of the network, whatever the hidden weights are; the network starts at zero output but the weights are random, not zero. [[damian2022neural]] states that its results also hold under a small random initialization that is not symmetric, by small modifications to the proof.
- This is the initialization of [[Gradient descent on a two-layer network learns a low-degree polynomial target]]; it is what lets the first step align the hidden weights with the target instead of cancelling. [[Gradient descent learns a planted parity that linear methods on any embedding cannot]] uses a different symmetric initialization, [[Symmetric initialization of a parity network]], with uniform hidden weights and a small non-zero bias rather than Gaussian hidden weights and zero bias.
- It differs from [[Symmetric initialization of a two-layer linear network]], which pairs the hidden weights so that the sum of their outer products is a multiple of the identity, and from [[Zero initialization]], which sets every parameter to zero.
