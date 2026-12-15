---
type: result
summary: A two-layer ReLU network of m units approximates any Barron-space target with squared L2 error at most three times its squared Barron norm over m, and constants independent of the input dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[e2021barron]]"
locator: "Theorem 4"
assumes: ["[[Target in the Barron space]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]"]
review: draft
---

Let the target $f^\star$ lie in the [[Target in the Barron space|Barron space]] with finite [[Barron norm (definition)|Barron norm]], and let $m \ge 1$. Then there is a two-layer ReLU network

$$\hat f(x) = \frac{1}{m}\sum_{j=1}^{m} a_j \, \varphi(b_j^\top x + c_j)$$

of $m$ units whose path norm is at most $2\lVert f^\star \rVert_{\mathrm{B}}$, and whose $L_2$ [[Approximation error (definition)|approximation error]] under a probability distribution on the cube satisfies

$$\lVert f^\star - \hat f \rVert_{L_2}^2 \le \frac{3 \lVert f^\star \rVert_{\mathrm{B}}^2}{m}.$$

Neither the exponent nor the constant in front of the norm depends on the input dimension $d$; the norm of the target itself may.

```quote
For any $f\in\mathcal{B}$ and $m>0$, there exists a two-layer neural network $f_{m}(\cdot;\Theta),f_{m}(\mathbf{x};\Theta)=\frac{1}{m}\sum_{k=1}^{m}a_{k}\sigma(\bm{b}_{k}^{T}\mathbf{x}+c_{k})$ ($\Theta$ denotes the parameters $\{(a_{k},\bm{b}_{k},c_{k}),k\in[m]\}$ in the neural network), such that $$\|f(\cdot)-f_{m}(\cdot;\Theta)\|^{2}\leq\frac{3\|f\|^{2}_{\mathcal{B}}}{m},$$ Furthermore, we have $$\|\Theta\|_{\mathcal{P}}:=\frac{1}{m}\sum_{j=1}^{m}|a_{j}|(\|\bm{b}_{j}\|_{1}+|c_{j}|)\leq 2\|f\|_{\mathcal{B}}.$$
```

```figure
id: barron-approximation-rate
title: Squared *L*₂ approximation error bound against the number of units *m*
about: The bound of Theorem 4 of E, Ma and Wu (2021): a two-layer ReLU network of m units approximates a target in the Barron space with squared L2 error at most 3 ∥f*∥_B² / m. The curve is that bound, not a simulation, for m from 1 to 100 on a logarithmic axis and squared L2 error from 0.005 to 15 on a logarithmic axis, with the Barron norm that the control sets. Neither the exponent nor the constant in front of the norm depends on the input dimension d.
x: number of units *m* | 1 .. 100 | log
y: squared *L*₂ error bound | 0.005 .. 15 | log
control: b | Barron norm ∥*f*⋆∥_B | 0.5, 1, 2 | 1
series: squared error bound | 3 * b^2 / x
```

## Proof

Theorem 4 of [[e2021barron]], proved in its Section 2.5.3 by a law of large numbers: the target is an expectation over single ReLU units, and $m$ units drawn from the distribution that represents it give a Monte Carlo estimate whose expected squared error is at most $3\lVert f^\star \rVert_{\mathrm{B}}^2/m$; the path norm of the drawn network is bounded by $2\lVert f^\star \rVert_{\mathrm{B}}$ with positive probability.

## Remarks

- The error is measured in $L_2$ with respect to a probability distribution on the cube that the paper does not specify; the Barron norm, by contrast, is an infimum over the distributions of the network's parameters, and no distribution on the inputs enters it. The bound is not a uniform bound over the inputs.
- The source writes the Barron norm as `\|f\|_{\mathcal{B}}`; here it is $\lVert f \rVert_{\mathrm{B}}$, because $\mathcal{B}$ is the squared bias of a risk throughout this wiki.
- The paper states the bound for $m > 0$; here $m$ is a positive integer, the number of units.
- The rate $m^{-1/2}$ is the Monte Carlo rate: it does not improve with the smoothness of the target, only with the size of its Barron norm. The paper argues in its introduction that in high dimension the Monte Carlo rate is the best one can hope for, so the rate does not distinguish approximation schemes and the norm is the better measure.
- Nothing here is trained: the weights are drawn from the distribution that represents the target, which is not known in practice.
