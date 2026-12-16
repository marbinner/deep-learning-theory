---
type: assumption
summary: The ridge-regression minimizer of the second layer has bounded Euclidean norm and a sup norm that vanishes as a power of the width.
axis: trajectory
source: "[[dandi2023how]]"
locator: "Assumption 6, equations (138) and (139)"
review: draft
---

There exist constants $D > 0$, $C > 0$ and an exponent $\omega > 0$ such that, with high probability as $n, d \to \infty$, the minimizer $\hat a$ of the second-layer ridge objective

$$\min_{a \in \mathbb{R}^m} \frac{1}{n} \sum_{i=1}^{n} \left( \langle a, \varphi_{\mathrm{CK}}(x_i) \rangle - f^\star(x_i) \right)^2 + \lambda \lVert a \rVert^2$$

satisfies

$$\lVert \hat a \rVert_2 \le D, \qquad \lVert \hat a \rVert_\infty \le C m^{-\omega} .$$

```quote
Define the following constraint set:

$$\mathcal{S}_{p}=\left\{{\boldsymbol{a}}\in\mathbb{R}^{d}\nonscript{}\>\middle|\nonscript{}\>\mathopen{}\lVert{\boldsymbol{a}}\rVert_{2}\leq R,\quad\lVert{\boldsymbol{a}}\rVert_{\infty}\leq Cp^{-\eta}\right\}.$$

(139)

We make the following assumption:

#### Assumption 6 .

There exist constants $R,C,\eta$ such that the minimizer $\hat{\bm{a}}_{\text{CK}}$ of the optimization problem defined by equation (138) lies in $\mathcal{S}_{p}$ with high probability as $n,d\rightarrow\infty$.
```

> [!notation]
> - $a$ — the output weights of the second layer.
> - $\hat a$ — the minimizer of the second-layer ridge objective.
> - $D$, $C$ — constants that bound the Euclidean and sup norms of the minimizer.
> - $\omega$ — the exponent of the width in the sup-norm bound.
> - $\varphi_{\mathrm{CK}}$ — the feature vector of the trained first layer.

## Remarks

- The source writes the width as `p` and its exponent as `\eta`; this note writes $m$ and $\omega$, because $\eta$ is the learning rate in the wiki's notation.
- The source says the condition can be enforced by constrained minimization, and in the overparameterized case follows from known arguments on the minimizer (Assumption 6 and the paragraph after it).
