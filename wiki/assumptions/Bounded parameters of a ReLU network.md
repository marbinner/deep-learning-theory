---
type: assumption
summary: Every weight vector and every scalar weight and bias of the ReLU network is bounded by M_{d,ε}=A(d+log(1/ε)) for even d and small ε.
axis: architecture
source: "[[bortolotto2026depth]]"
locator: "Section 1 and Corollary 1.4"
review: draft
---

There exist universal constants $\varepsilon_{0}\in(0,1)$, $A\ge1$ and $d_{1}\ge1$ such that for every even $d\ge d_{1}$ and every $0<\varepsilon\le\varepsilon_{0}$, the parameters of the network are bounded by

$$M_{d,\varepsilon}:=A\bigl(d+\log(1/\varepsilon)\bigr),$$

with the Euclidean norm for weight vectors and the absolute value for scalar weights and biases. The bound grows linearly with $d$ and logarithmically with the inverse accuracy.

```quote
When discussing bounds on parameters of these networks, we use the Euclidean norm for weight vectors and the absolute value for scalar weights and biases. [...] There exist constants $\epsilon_{0}\in(0,1)$, $A\geq 1$, and $d_{1}\geq 1$ such that for every even $d\geq d_{1}$ and every $0<\epsilon\leq\epsilon_{0}$, setting $B_{d,\epsilon}:=A\bigl(d+\log(1/\epsilon)\bigr)$ the function [...] has the following properties: [...] Every depth-2 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$ and which satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$ has width $$\Omega\!\left(\frac{2^{d/4}}{\bigl(d+\log(1/\epsilon)\bigr)^{2}}\right).$$ - (ii) There exists a depth-3 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$, whose error satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$, and whose width is $$O\!\left(\frac{d^{5/2}\bigl(d+\log(1/\epsilon)\bigr)}{\epsilon}\right).$$ The remainder of the paper is organized as follows.
```

> [!notation]
> - $M_{d,\varepsilon}$ — the bound on every parameter of the network at dimension $d$ and accuracy $\varepsilon$; the source writes it `B_{d,\epsilon}`.
> - $\varepsilon_{0}$ — the small constant below which the parameter bound and the separation hold; the source writes it `\epsilon_0`.
> - $A$ — the constant multiplying $d+\log(1/\varepsilon)$ in the parameter bound; the source writes it `A`.
> - $d_{1}$ — the threshold on the even dimension; the source writes it `d_1`.
> - $\varepsilon$ — the approximation accuracy.

## Remarks

- This is a bound on the parameters, not a rounding of them: the weights remain real numbers and the bound still grows with $d$ and $\log(1/\varepsilon)$.
- The source compares against networks with larger parameters in the lower bound: the bound is part of the hypothesis of the depth-2 lower bound, and the depth-3 construction meets the same bound up to a universal constant.
- The source writes the bound as `B_{d,\epsilon}`; this wiki writes it $M_{d,\varepsilon}$ because $B$ is the batch size.
