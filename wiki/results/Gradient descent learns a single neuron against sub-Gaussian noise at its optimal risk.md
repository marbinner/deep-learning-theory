---
type: result
summary: "When labels are a target neuron plus zero-mean sub-Gaussian noise, gradient descent on bounded inputs reaches the optimal population risk plus a term of order n to the minus one half."
rigor: proved
kind: theorem
provenance: published
source: "[[frei2020agnostic]]"
locator: "Theorem 4.1"
assumes: ["[[Bias-free single neuron]]", "[[Strictly increasing Lipschitz activation]]", "[[Sub-Gaussian label noise around a single-neuron teacher]]", "[[Inputs in a ball of bounded norm]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Zero initialization]]"]
independent-of: [regime]
quantity: ["[[Population risk]]"]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let every input satisfy $\lVert x \rVert \le \varrho$ almost surely ([[Inputs in a ball of bounded norm]]) and let the labels come from a target bias-free single neuron plus zero-mean sub-Gaussian noise ([[Sub-Gaussian label noise around a single-neuron teacher]]): there is a weight $v$ with $\lVert v \rVert \le 1$ such that $\mathbb{E}[y \mid x] = \varphi(v^\top x)$ and $\varphi(v^\top x) - y$ is $s$-sub-Gaussian conditional on $x$. Let the student be a bias-free neuron with the same strictly increasing Lipschitz activation $\varphi$ ([[Strictly increasing Lipschitz activation]]), trained on the [[Squared loss|squared loss]] by [[Gradient descent (definition)|gradient descent]] from [[Zero initialization|zero]].

Write

$$F(w) = \frac{1}{2}\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[(\varphi(w^\top x)-y)^2\big], \qquad \mathsf{OPT} = \min_{\lVert w \rVert \le 1} F(w) = F(v).$$

Fix a step size $\eta \le \frac{1}{4}G_\varphi^{-2}\varrho^{-2}$ and let $\gamma$ be the derivative lower bound of the strictly increasing assumption for $\rho = 2\varrho$. There is an absolute constant $c_0 > 0$ such that for every $\delta > 0$, with probability at least $1 - \delta$, gradient descent run for

$$T = \Big\lceil \frac{\eta^{-1}\sqrt{n}}{c_0 G_\varphi \varrho s \sqrt{\log(4d/\delta)}} \Big\rceil$$

iterations finds weights $w_t$, $t < T$, satisfying

$$F(w_t) \le \mathsf{OPT} + C_1 n^{-1/2} + C_2 n^{-1/2}\sqrt{\log(8/\delta)} + C_3 n^{-1/2}\sqrt{\log(4d/\delta)},$$

where $C_1$, $C_2$ and $C_3$ depend only on $\varrho$, $G_\varphi$, $\gamma$ and $s$, as in the source's display (4.1).

```quote
Suppose $\mathcal{D}_{x}$ satisfies $\left\|x\right\|_{2}\leq B_{X}$ a.s. and $\mathbb{E}[y|x]=\sigma(v^{\top}x)$ for some $\left\|v\right\|_{2}\leq 1$. Assume that $\sigma(v^{\top}x)-y$ is $s$-sub-Gaussian. Assume gradient descent is initialized at $w_{0}=0$ and fix a step size $\eta\leq(1/4)L^{-2}B_{X}^{-2}$. If $\sigma$ satisfies Assumption 3.1, let $\gamma$ be the constant corresponding to $\rho=2B_{X}$. There exists an absolute constant $c_{0}>0$ such that for any $\delta>0$, with probability at least $1-\delta$, gradient descent for $T=\eta^{-1}\sqrt{n}/(c_{0}LB_{x}s\sqrt{\log(4d/\delta)})$ iterations finds weights $w_{t}$, $t<T$, satisfying

$$F(w_{t})\leq\mathsf{OPT}+C_{1}n^{-1/2}+C_{2}n^{-1/2}\sqrt{\log(8/\delta)}+C_{3}n^{-1/2}\sqrt{\log(4d/\delta)},$$

(4.1)

where $C_{1}=4L^{3}B_{X}^{2}$, $C_{2}=2\sqrt{2}L^{2}B_{X}^{2}\sqrt{2}$, and $C_{3}=4c_{0}\gamma^{-1}L^{2}sB_{X}$.
```

> [!notation]
> - $\varrho$ — the almost-sure bound on the norm of an input.
> - $v$ — the weight vector of the target neuron, with norm at most one.
> - $s$ — the sub-Gaussian parameter of the residual around the target.
> - $F$ — the population squared risk of the student.
> - $\mathsf{OPT}$ — the smallest population risk of the student.
> - $G_\varphi$ — the Lipschitz constant of the activation.
> - $\gamma$ — the lower bound on the derivative of $\varphi$ on $[-\rho,\rho]$ for $\rho = 2\varrho$.
> - $\delta$ — the failure probability.
> - $c_0$ — an absolute positive constant.
> - $T$ — the number of gradient descent iterations.
> - $C_1$, $C_2$, $C_3$ — the constants in the risk bound.

## Proof

In the source, Theorem 4.1 is proved in Appendix C. The assumption that $\mathbb{E}[y \mid x] = \varphi(v^\top x)$ makes the zero-mean noise terms concentrate around zero, improving the gradient lower bound in the proof of the agnostic theorem; the source combines this with the concentration of the empirical risk and the activation conditions of Assumption 3.1. The proof is not reproduced here.

## Remarks

- The source writes the activation as `σ`, the input bound as `B_X` (and once `B_x` in the iteration count), the Lipschitz constant as `L`, and the dimension as `d`; this note writes $\varphi$, $\varrho$ and $G_\varphi$.
- The theorem is stated in the source for both strictly increasing activations and ReLU with marginal spread; this note records the strictly increasing branch, which is the branch stated in the first part of Theorem 4.1 without Assumption 3.2.
- The source allows the noise to depend on the input through its conditional distribution; it requires only $\mathbb{E}[y \mid x] = \varphi(v^\top x)$ and the sub-Gaussian tail. If the noise is identically zero, the realizable results of Appendix D have faster rates.
