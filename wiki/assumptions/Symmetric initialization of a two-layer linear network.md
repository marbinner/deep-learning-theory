---
type: assumption
aliases: [Symmetric initialization of a two-layer linear network]
summary: The output weights of a two-layer linear network come in pairs of opposite signs and the hidden weight matrices pair the same way, so the output of the network is zero at initialization.
axis: initialization
source: "[[li2022analyzing]]"
locator: "Appendix C.1"
review: draft
---

A [[Two-layer linear network (definition)|two-layer linear network]] of width $m$ is initialized with

$$a_q \sim \operatorname{Unif}(\{-1, 1\}), \quad a_{q+m/2} = -a_q, \quad q = 1, \dots, m/2,$$

$$\sum_{q=1}^{m/2} w_q w_q^\top = \frac{m}{2d} I_d, \quad w_{q+m/2} = w_q, \quad q = 1, \dots, m/2,$$

so that the prediction of the network at initialization is zero on every input, $f(x; \theta_0) = 0$.

> [!notation]
> - $q$ — the index of a hidden unit, from $1$ to $m$.
> - $\Lambda$ — the sharpness of the loss as a function of the iterate: the largest eigenvalue of the Gram matrix of the network.

```quote
Initialization: We run GD on the loss and start from symmetric initialization for the weights, which guarantees ${\bm{F}}(0)=0$. [...] $a_{q}\sim\operatorname{Unif}(\{-1,1\}),\ a_{q+m/2}=-a_{q},\ q=1,2,...,m/2$ [...] $\sum_{q=1}^{m/2}\bm{w}_{q}\bm{w}_{q}^{\top}=\frac{m}{2d}\bm{I}_{d},\bm{w}_{q+m/2}=\bm{w}_{q},\ q=1,2,...,m/2$
```

## Remarks

- The symmetry of the output weights makes the sum of the output weights zero, and with it the prediction of the network, whatever the hidden weights are; the hidden weights are chosen so that the sum of their outer products is a multiple of the identity. The source states that the initialization guarantees $f(0) = 0$.
- The initialization is not zero: the weights are random, and the sharpness at initialization is positive. The source computes $\Lambda(0) = \frac{m \lambda_1 (d+1)}{d} \cdot \frac{2}{mn}$ and takes the step size below $\frac{nd}{(d+1)\lambda_1}$ so that the sharpness starts below the stability threshold $2/\eta$; see [[Sharpness below the stability threshold]].
- [[li2022analyzing]] uses this initialization in its proof of progressive sharpening; the empirical observations of the paper use ordinary random initializations.
