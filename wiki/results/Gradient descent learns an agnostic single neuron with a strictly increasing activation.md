---
type: result
summary: "Under bounded data and a strictly increasing Lipschitz activation, gradient descent from zero reaches population risk at most a constant times the optimal risk plus a term of order n to the minus one half."
rigor: proved
kind: theorem
provenance: published
source: "[[frei2020agnostic]]"
locator: "Theorem 3.3"
assumes: ["[[Bias-free single neuron]]", "[[Strictly increasing Lipschitz activation]]", "[[Agnostic labels]]", "[[Data distribution with bounded support]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Zero initialization]]"]
independent-of: [regime]
quantity: ["[[Population risk]]"]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the data distribution have bounded support ([[Data distribution with bounded support]]): $\lVert x \rVert \le \varrho$ and $\lvert y \rvert \le y_{\max}$ almost surely. No relation is assumed between the labels and the inputs ([[Agnostic labels]]), and the loss is the [[Squared loss]]. Let the model be a bias-free single neuron $x \mapsto \varphi(w^\top x)$ whose activation $\varphi$ is continuous, strictly increasing and Lipschitz in the sense of [[Strictly increasing Lipschitz activation]], with Lipschitz constant $G_\varphi$, and write

$$F(w) = \frac{1}{2}\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[(\varphi(w^\top x)-y)^2\big], \qquad \mathsf{OPT} = \min_{\lVert w \rVert \le 1} F(w), \qquad v = \arg\min_{\lVert w \rVert \le 1} F(w).$$

Take $a = (\lvert \varphi(\varrho) \rvert + y_{\max})^2$, let $\gamma$ be the derivative lower bound of the assumption for $\rho = 2\varrho$, and fix a step size $\eta \le \frac{1}{8}\gamma G_\varphi^{-3}\varrho^{-2}$. As in the source's agnostic section assume $0 < \mathsf{OPT} \le 1$; the realizable case is treated separately. For any $\delta > 0$, with probability at least $1 - \delta$, [[Gradient descent (definition)|gradient descent]] initialized at [[Zero initialization|zero]] and run for

$$T = \Big\lceil \eta^{-1}\gamma^{-1}G_\varphi^{-1}\varrho^{-1}\big[\mathsf{OPT} + a n^{-1/2}\log^{1/2}(4/\delta)\big]^{-1} \Big\rceil$$

iterations finds weights $w_t$, $t < T$, with

$$F(w_t) \le C_1 \mathsf{OPT} + C_2 n^{-1/2},$$

where $C_1 = 12\gamma^{-3}G_\varphi^3 + 2$ and $C_2 = O\big(G_\varphi^3\varrho^2\sqrt{\log(1/\delta)} + C_1 a \sqrt{\log(1/\delta)}\big)$.

```quote
Suppose the marginals of $\mathcal{D}$ satisfy $\left\|x\right\|_{2}\leq B_{X}$ a.s. and $|y|\leq B_{Y}$ a.s. Let $a:=(|\sigma(B_{X})|+B_{Y})^{2}$. When $\sigma$ satisfies Assumption 3.1, let $\gamma>0$ be the constant corresponding to $\rho=2B_{X}$ and fix a step size $\eta\leq(1/8)\gamma L^{-3}B_{X}^{-2}$. For any $\delta>0$, with probability at least $1-\delta$, gradient descent initialized at the origin and run for $T=\lceil\eta^{-1}\gamma^{-1}L^{-1}B_{X}^{-1}[\mathsf{OPT}+an^{-1/2}\log^{1/2}(4/\delta)]^{-1}\rceil$ iterations finds weights $w_{t}$, $t<T$, such that

$$F(w_{t})\leq C_{1}\mathsf{OPT}+C_{2}n^{-1/2},$$

(3.2)

where $C_{1}=12\gamma^{-3}L^{3}+2$ and $C_{2}=O(L^{3}B_{X}^{2}\sqrt{\log(1/\delta)}+C_{1}a\sqrt{\log(1/\delta)})$.
```

> [!notation]
> - $\varrho$ — the almost-sure bound on the norm of an input.
> - $y_{\max}$ — the almost-sure bound on the absolute value of a label.
> - $F$ — the population squared risk of the bias-free neuron.
> - $\mathsf{OPT}$ — the smallest population risk over weights of norm at most one.
> - $v$ — a weight vector of norm at most one attaining $\mathsf{OPT}$.
> - $G_\varphi$ — the Lipschitz constant of the activation.
> - $\gamma$ — the lower bound on the derivative of the activation on $[-\rho,\rho]$ for $\rho = 2\varrho$.
> - $a$ — the constant $(\lvert \varphi(\varrho) \rvert + y_{\max})^2$.
> - $\delta$ — the failure probability.
> - $T$ — the number of gradient descent iterations.
> - $C_1$, $C_2$ — the constants in the risk bound.

## Proof

In the source, Theorem 3.3 for strictly increasing activations is proved in Section 3.1. The proof introduces the auxiliary error $H(w)$, shows with Lemma 3.6 that the gradient has a lower bound in the direction of $v$, and uses a Rademacher bound (Lemma 3.8) to pass from the empirical risk to the population risk. The proof is not reproduced here.

## Remarks

- The source writes the activation as `σ`, the input and label bounds as `B_X` and `B_Y`, the Lipschitz constant as `L`, and the population risk as `F`. This note writes $\varphi$, $\varrho$, $y_{\max}$ and $G_\varphi$, because the wiki reserves $L$ for depth and uses $\gamma$ for the derivative bound.
- The algorithm is gradient descent on the empirical risk with a fixed small step size, initialized at zero; the result does not require a small random initialization.
- The bound is agnostic: $\mathsf{OPT}$ may be positive, and the guarantee is at most a constant multiple $C_1$ of it plus a statistical term. The source shows $C_1$ can be larger than one in general.
