---
type: assumption
summary: "The optimizer is gradient flow, gradient descent or stochastic gradient descent on the population squared risk."
axis: algorithm
source: "[[yehudai2020learning]]"
locator: "Section 2 and Theorem 3.1"
models: ["[[Learning a single neuron]]"]
review: draft
---

The parameters are updated by one of three standard gradient methods applied to the population objective $F$, the expected squared loss on the data distribution: gradient flow $\dot w = -\nabla F(w)$; gradient descent $w_{t+1} = w_t - \eta \nabla F(w_t)$, starting from $w_0$; or stochastic gradient descent, which at each step draws one fresh input $x_t$ from the data distribution and takes a step with the resulting stochastic gradient on the population loss.

```quote
In our paper, we focus on the following three standard gradient methods:
- Gradient Descent: We initialize at some $\mathbf{w}_{0}$ and set a fixed learning rate $\eta$. At each iteration $t>0$, we do a single step in the negative direction of the gradient: $\mathbf{w}_{t+1}=\mathbf{w}_{t}-\eta\nabla F(\mathbf{w}_{t}).$
- Stochastic Gradient Descent (SGD): We initialize at some $\mathbf{w}_{0}$ and set a fixed learning rate $\eta$. At each iteration $t>0$, we sample an input $\mathbf{x}_{t}\sim\mathcal{D}$, and calculate a stochastic gradient: $$g_{t}=\left(\sigma(\mathbf{w}_{t}^{\top}\mathbf{x}_{t})-\sigma(\mathbf{v}^{\top}\mathbf{x}_{t})\right)\cdot\sigma^{\prime}(\mathbf{w}_{t}^{\top}\mathbf{x}_{t})\mathbf{x}_{t}$$ and do a single step in the negative direction of the stochastic gradient: $\mathbf{w}_{t+1}=\mathbf{w}_{t}-\eta g_{t}.$ Note that here we consider SGD on the population loss, which is different from SGD on a fixed training set. [...] However, for simplicity we will focus on $B=1$.
- Gradient Flow: We initialize at some $\mathbf{w}(0)$, and for every $t>0$, we set $\mathbf{w}(t)$ to be the solution of the differential equation: $\dot{\mathbf{w}}(t)=-\nabla F(\mathbf{w}(t)).$ This can be thought of as a continuous form of gradient descent, where we consider an infinitesimal learning rate.
```

> [!notation]
> - $F$ — the population objective that the method minimizes: the expected squared loss on the data distribution.
> - $w_0$ — the initial weight vector of the gradient method.

## Remarks

- The source writes the parameters as `\mathbf{w}`, `\mathbf{w}_t` and `\mathbf{w}(t)`, and the population objective as `F`; this note keeps $F$ and writes the weight vector as $w$.
- The source says its proof techniques extend to mini-batch stochastic gradient descent with batches of size $B$, but it analyzes one sample per step (Section 2).
