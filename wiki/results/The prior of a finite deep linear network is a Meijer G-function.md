---
type: result
summary: The marginal prior of the output preactivation of a finite deep linear network with Gaussian weights, at a single input, is a Meijer G-function of the squared norm, for any depths and widths.
rigor: proved
kind: theorem
provenance: published
source: "[[zavatoneveth2021exact]]"
locator: "Section 3.2, Eqs. (13)-(14)"
assumes: ["[[Bias-free Gaussian weights with per-layer variances]]", "[[One fixed input example]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a fully connected feedforward network with $L$ layers, of which $L - 1$ hidden, all of finite widths $m_1, \dots, m_{L-1}$, linear activations, no biases, and weights drawn from [[Bias-free Gaussian weights with per-layer variances]], with variances $\sigma_1^2, \dots, \sigma_L^2$. Fix one input $x$ and let $y$ be the vector of the network's output preactivations, and let

$$\kappa = \sigma_1 \sigma_2 \cdots \sigma_L \, \lVert x \rVert$$

be the scale the prior fixes. Then the marginal prior of $y$ is radial and its density is

$$p(y \mid x) = \frac{\gamma}{(2^L \pi \kappa^2)^{m_L/2}} \, G^{L,0}_{0,L}\!\left(\frac{\lVert y \rVert^2}{2^L \kappa^2}\right), \qquad \gamma = \prod_{\ell=1}^{L-1} \frac{1}{\Gamma(m_\ell / 2)},$$

with $G$ the Meijer $G$-function and $\Gamma$ the gamma function. For two layers this is the density of a sum of $m_1/2$ i.i.d. multivariate Laplace vectors with covariance $2\kappa^2 I$, the interpretation the source reads off its own formula. As the widths grow with $\kappa = (m_1 \cdots m_{L-1})^{-1/2}\vartheta$ and $\vartheta$ fixed, so that the variance of the preactivations stays finite, the density tends to the Gaussian of the [[Neural network Gaussian process (definition)|neural network Gaussian process]]: this is the source's Eq. (20) and Section 4.3, and at fixed $\kappa$ the variance grows with the widths and there is no such limit.

```quote
With this definition, the characteristic function and density of the prior of a deep linear network are given as

$\displaystyle\varphi_{d}^{\textrm{lin}}(\mathbf{q}_{d}\,|\,\mathbf{x})=\gamma_{d}G_{d-1,1}^{1,d-1}\left(2^{d-2}\kappa_{d}^{2}\|\mathbf{q}_{d}\|^{2}\,\bigg|\,\begin{matrix}1-n_{1}/2,\ldots,1-n_{d-1}/2\\ 0\end{matrix}\right)$

(13)

and [...] (14)

respectively, where we define the quantities

$\displaystyle\kappa_{d}\equiv\sigma_{1}\cdots\sigma_{d}\|\mathbf{x}\|\quad\textrm{and}\quad\gamma_{d}\equiv\prod_{\ell=1}^{d-1}\frac{1}{\Gamma(n_{\ell}/2)}$

(15)

for brevity.
```

> [!notation]
> - $\kappa$ — the scale $\sigma_1 \cdots \sigma_L \lVert x \rVert$ that fixes the width of the prior of the output preactivations; the source writes `\kappa_d` with `d` counting all layers.
> - $G$ — the Meijer $G$-function, a special function that contains most classical special functions as special cases; the source writes it with superscripts and subscripts that count its arguments.
> - $\gamma$ — the product of the reciprocals of the gamma functions of half the hidden widths.
> - $\Gamma$ — the gamma function.
> - $\vartheta$ — the width-independent scale $\kappa (m_1 \cdots m_{L-1})^{1/2}$ whose being fixed is what the Gaussian limit of Section 4.3 assumes; the source writes it `\varkappa_d`.

## Proof

In the source, Appendix A: the characteristic function is radial, so the density follows from the Hankel transform of the Meijer $G$-function, computed by induction on the depth with the identities of Appendix A.1; the two-layer case is worked out directly in Section 3.1.

## Remarks

- The functional form of the density depends only on the differences $m_\ell - m_L$ between the hidden widths and the output width, so for a network with wide outer layers and a narrow bottleneck the prior is qualitatively more similar to that of a uniformly narrow network than to that of a uniformly wide one, as the source's Figure 2 shows.
- The Gaussian limit is the [[Neural network Gaussian process (definition)|neural network Gaussian process]] kernel of the linear network at one input, which is $\kappa^2$ times the identity in the output components; at finite width the components are uncorrelated but the joint law is not Gaussian.
- The source states the result for `d` layers counting the output layer; this wiki counts $L$ layers the same way, and its $m_\ell$ are the source's `n_\ell`.
- The moments of the norm are also closed form, Eq. (17) of the source: $\mathbb{E}\lVert y \rVert^m = 2^{Lm/2} \kappa^m \prod_{\ell=1}^{L} (m_\ell/2)^{\overline{m/2}}$ with the rising factorial.
