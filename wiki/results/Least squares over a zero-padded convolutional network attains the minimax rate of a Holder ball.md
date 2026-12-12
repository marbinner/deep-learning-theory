---
type: result
summary: Least squares over a zero-padded convolutional network with a weight constraint, with depth and weight bound chosen as powers of the sample size over its logarithm cubed, attains the minimax rate of a Hölder ball up to a logarithmic factor.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2024rates]]"
locator: "Theorem 8"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[The weights of a zero-padded convolutional network satisfy a product bound]]", "[[Labels with a finite exponential moment of their square]]", "[[Squared loss]]", "[[Training set drawn independently from the data distribution]]", "[[Depth and weight bound grow as powers of the sample size]]", "[[Rectified linear activation]]"]
independent-of: [initialization, algorithm]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $0 < \alpha < (d+3)/2$ and $R > 0$, and let the regression function lie in the Hölder ball of smoothness $\alpha$ and radius $R$. Let the estimator be the least squares minimizer over the class $\mathcal{CNN}(s, J, L_n, M_n)$ with $s \in [2:d]$, $J \ge 6$ channels, and the depth and the weight bound chosen as in [[Depth and weight bound grow as powers of the sample size]], under [[Labels with a finite exponential moment of their square]] and [[Training set drawn independently from the data distribution|i.i.d.]] samples. If the estimator is truncated at level $B_n = c_1 \log n$ for some constant $c_1 > 0$, then its squared $L^2$ error satisfies

$$\mathbb{E}\left[\lVert \pi_{B_n} \widehat{f}_n - h \rVert_{L^2(\mu)}^2\right] \lesssim \left(\frac{\log^3 n}{n}\right)^{2\alpha/(2\alpha+d)},$$

and the rate $n^{-2\alpha/(2\alpha+d)}$ is minimax optimal for learning functions in the Hölder ball, so the estimator is minimax up to the factor $(\log^3 n)^{2\alpha/(2\alpha+d)}$.

```quote
Assume that the condition (11) holds and the regression function $h\in\mathcal{H}^{\alpha}(R)$ for some $0<\alpha<(d+3)/2$ and $R>0$. Let $\widehat{f}_{n}$ be the estimator defined by (10) with $\mathcal{F}_{n}=\mathcal{CNN}(s,J,L_{n},M_{n})$, where $s\in[2:d]$, $J\geq 6$ and [...] If $B_{n}=c_{1}\log n$ for some constant $c_{1}>0$, then

$$\mathbb{E}_{\mathcal{D}_{n}}\left[\|\pi_{B_{n}}\widehat{f}_{n}-h\|_{L^{2}(\mu)}^{2}\right]\lesssim\left(\frac{\log^{3}n}{n}\right)^{\frac{2\alpha}{2\alpha+d}}.$$
```

> [!notation]
> - $\widehat{f}_n$ — the least squares estimator over the network class, computed from the sample of $n$ examples.
> - $h$ — the regression function: the conditional mean of the label given the input, which the estimator reconstructs.
> - $\mu$ — the marginal distribution of the inputs.
> - $s$ — the filter size of the convolutional layers, an integer with $2 \le s \le d$.
> - $J$ — the number of channels of the convolutional layers, with $J \ge 6$.

## Proof

In the source, Section 3. The upper bound combines the approximation rate of Theorem 1 with the covering-number bound of Theorem 7 for the constrained class, of order $L$ times the logarithm of $LM$ over the covering radius, and balances the approximation error against the estimation error of the least squares estimator; the depth and the weight bound are chosen as powers of $n/\log^3 n$ to do so. The minimax lower bound is classical, which the source cites from its reference [33].

## Remarks

- The estimator is the truncated least squares minimizer: the truncation at level $B_n = c_1 \log n$ does not increase the error because the regression function is bounded, and the truncation can be implemented by a convolutional network (the source notes this).
- The rate is minimax up to the factor $(\log^3 n)^{2\alpha/(2\alpha+d)}$: the source states that $n^{-2\alpha/(2\alpha+d)}$ is minimax optimal for the Hölder ball and that the estimator attains it up to logarithmic factors.
- The choice of the depth and the weight bound as powers of $n/\log^3 n$ is part of the estimator, not of the architecture; the source does not claim optimality for other choices.
- The source notes that earlier work proved optimal rates for residual-network convolutional networks only under the requirement that the depth of the residual blocks grows with the sample size, or that the blocks are suitably masked; Theorem 8 removes that requirement for the smoothness range $\alpha < (d+3)/2$.
- The approximation counterpart is [[A convolutional network with one-side zero padding and a weight constraint approximates a Holder target at the rate of depth to the minus smoothness over the dimension]].