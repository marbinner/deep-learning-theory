---
type: result
summary: "With bounded data and marginal spread of the inputs, gradient descent from zero on a bias-free ReLU neuron reaches population risk of order the square root of the optimal risk plus n to the minus one quarter."
rigor: proved
kind: theorem
provenance: published
source: "[[frei2020agnostic]]"
locator: "Theorem 3.3"
assumes: ["[[Bias-free single neuron]]", "[[Rectified linear activation of a single neuron]]", "[[Marginal spread of the input distribution]]", "[[Agnostic labels]]", "[[Data distribution with bounded support]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Zero initialization]]"]
independent-of: [regime]
quantity: ["[[Population risk]]"]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the data distribution have bounded support ([[Data distribution with bounded support]]): $\lVert x \rVert \le \varrho$ and $\lvert y \rvert \le y_{\max}$ almost surely, with no relation assumed between labels and inputs ([[Agnostic labels]]) and the [[Squared loss]] as objective. Let the model be a bias-free ReLU neuron ([[Rectified linear activation of a single neuron]]) and assume that the input distribution satisfies [[Marginal spread of the input distribution]] with constants $\alpha$ and $\beta$.

Write

$$F(w) = \frac{1}{2}\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[(\max(0,w^\top x)-y)^2\big], \qquad \mathsf{OPT} = \min_{\lVert w \rVert \le 1} F(w).$$

As in the source's agnostic section assume $0 < \mathsf{OPT} \le 1$; the realizable case $\mathsf{OPT}=0$ is treated separately. Take $a = (\max(0,\varrho) + y_{\max})^2$ and $\nu = \alpha^4\beta/(8\sqrt{2})$. Fix a step size $\eta \le \frac{1}{4}\varrho^{-2}$. For any $\delta > 0$, with probability at least $1 - \delta$, [[Gradient descent (definition)|gradient descent]] initialized at [[Zero initialization|zero]] and run for

$$T = \Big\lceil \eta^{-1}\varrho^{-1}\big[\mathsf{OPT} + a n^{-1/2}\log^{1/2}(4/\delta)\big]^{-1/2} \Big\rceil$$

iterations finds a point $w_t$ with

$$F(w_t) \le C_1 \mathsf{OPT}^{1/2} + C_2 n^{-1/4} + C_3 n^{-1/2},$$

where $C_1 = O(\varrho \nu^{-1})$, $C_2 = O(C_1 a^{1/2}\log^{1/4}(1/\delta))$ and $C_3 = O(\varrho^2 \nu^{-1}\log^{1/2}(1/\delta))$.

```quote
Suppose the marginals of $\mathcal{D}$ satisfy $\left\|x\right\|_{2}\leq B_{X}$ a.s. and $|y|\leq B_{Y}$ a.s. Let $a:=(|\sigma(B_{X})|+B_{Y})^{2}$. [...] When $\sigma$ is ReLU, further assume that $\mathcal{D}_{x}$ satisfies Assumption 3.2 for constants $\alpha,\beta>0$, and let $\nu=\alpha^{4}\beta/8\sqrt{2}$. Fix a step size $\eta\leq(1/4)B_{X}^{-2}$. For any $\delta>0$, with probability at least $1-\delta$, gradient descent initialized at the origin and run for $T=\lceil\eta^{-1}B_{X}^{-1}[\mathsf{OPT}+an^{-1/2}\log^{1/2}(4/\delta)]^{-1/2}\rceil$ iterations finds a point $w_{t}$ such that

$$F(w_{t})\leq C_{1}\mathsf{OPT}^{1/2}+C_{2}n^{-1/4}+C_{3}n^{-1/2},$$

(3.3)

where $C_{1}=O(B_{X}\nu^{-1})$, $C_{2}=O(C_{1}a^{1/2}\log^{1/4}(1/\delta))$, and $C_{3}=O(B_{X}^{2}\nu^{-1}\log^{1/2}(1/\delta))$.
```

> [!notation]
> - $\varrho$ — the almost-sure bound on the norm of an input.
> - $y_{\max}$ — the almost-sure bound on the absolute value of a label.
> - $F$ — the population squared risk of the bias-free ReLU neuron.
> - $\mathsf{OPT}$ — the smallest population risk over weights of norm at most one.
> - $\alpha$, $\beta$ — the constants of the marginal spread condition.
> - $\nu$ — the constant $\alpha^4\beta/(8\sqrt{2})$ of the source.
> - $a$ — the constant $(\max(0,\varrho) + y_{\max})^2$.
> - $\delta$ — the failure probability.
> - $T$ — the number of gradient descent iterations.
> - $C_1$, $C_2$, $C_3$ — the constants in the risk bound.

## Proof

In the source, Theorem 3.3 for the ReLU is proved in Section 3.2. Since the ReLU is not strictly increasing, the proof replaces the strong derivative lower bound by Fact 3.10 for nondecreasing Lipschitz functions and Lemma 3.11, obtaining an upper bound on the auxiliary error of order $\mathsf{OPT}^{1/2}$; Lemma 3.5 converts it to the gradient bound needed for Claim 3.4, which gives the population risk bound. The proof is not reproduced here.

## Remarks

- The source writes the activation as `σ`, the input and label bounds as `B_X` and `B_Y`, and the marginal density as `p_{w,u}`. This note writes $\sigma$'s role as the ReLU, $\varrho$ and $y_{\max}$; the marginal spread constants keep the source's symbols $\alpha$ and $\beta$.
- The factor $\mathsf{OPT}^{1/2}$ is weaker than the $O(\mathsf{OPT})$ guarantee the source proves for strictly increasing activations. The source states that it is unsure whether this square-root factor is an artifact of its analysis or necessary (Section 3).
- The condition on the input is the marginal spread of [[Marginal spread of the input distribution]], which the source notes holds for log-concave distributions such as the Gaussian and uniform distributions with constants of order one (Assumption 3.2; Section 3).
