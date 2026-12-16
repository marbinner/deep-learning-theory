---
type: result
summary: With width, input dimension and sample size growing together, the average hidden-layer kernel of a deep linear Bayesian network tends to the Gaussian process kernel and carries a target-dependent term of order one over the width.
rigor: heuristic
provenance: published
source: "[[li2021statistical]]"
locator: "Section V.1, Eq. (50)"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Proportional asymptotics]]", "[[Full-rank input Gram matrix]]"]
independent-of: ["algorithm"]
quantity: ["[[Posterior feature kernel of a Bayesian network]]"]
about: ["[[Bayesian feature learning at finite width]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L$ layers, of which $L-1$ are hidden, all of a common width $m$, and a linear readout of one output, $c = 1$. Let every layer have [[Gaussian prior on the weights|independent Gaussian weights]] of variance $\sigma_w^2$, and let the biases be zero. The source writes the cost of its Eq. (2) with the temperature $T$ in the $L_2$ regularization term and takes $T \to 0$, so that the weights are those that fit the sample exactly; its Gibbs distribution at that $T$ is equivalent to the posterior of the weights under a Gaussian prior, which is the wiki's [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at the inverse temperature $\beta = T^{-1}$. Let the sizes grow under [[proportional asymptotics]], with $n, d, m \to \infty$ and the ratio $n/m$ converging to a positive constant below one, the wide regime, and let the [[Full-rank input Gram matrix|input Gram matrix be invertible]].

Then the posterior average of the [[Posterior feature kernel of a Bayesian network|feature kernel]] of layer $l$ is

$$\bigl\langle K^{(l)} \bigr\rangle = \sigma_w^{2l}\Bigl(1 - \frac{1}{m}\Bigr)^{l} G_{xx} + \frac{b_l}{m} \, Y Y^\top + o\Bigl(\frac{1}{m}\Bigr),$$

where $G_{xx} = X X^\top / d$ is the $n \times n$ Gram matrix of the training inputs and $Y Y^\top$ is that of the training labels, and

$$b_l = \sigma_w^{2l-2} \, u_0^{-(L-1)} \, \frac{u_0^{l}\sigma_w^{-2l} - 1}{u_0\sigma_w^{-2} - 1},$$

with $u_0$ the renormalization factor of the source, the solution of

$$1 - \frac{u_0}{\sigma_w^2} = \frac{n}{m}\Bigl(1 - u_0^{-(L-1)} r_0\Bigr), \qquad r_0 = \frac{1}{n} \, Y^\top \bigl(\sigma_w^2 G_{xx}\bigr)^{-1} Y .$$

The first term equals the [[Neural network Gaussian process|Gaussian process]] kernel to leading order in the width: the source says the weight-averaged kernel matrices are, to leading order in the width, identical to those resulting from Gaussian weights, and that the non-Gaussianity appears in the mean kernels only in the corrections of order one over the width. The second term is of order $1/m$, is proportional to the target Gram matrix, and its size relative to the first grows with the depth $l$: it is the term in which the source's correction encodes the output task, through $YY^\top$ and $u_0$. The source makes no assumption about the training inputs or the target outputs beyond the limit, so the statement does not restrict the target; the correction depends on the target through $YY^\top$ and $r_0$.

> [!notation]
> - $T$ — the source's temperature of the Gibbs distribution on the weights, which the wiki writes as the inverse temperature $\beta = T^{-1}$ of the Gaussian likelihood.
> - $G_{xx}$ — the $n \times n$ Gram matrix of the training inputs, $X X^\top / d$.
> - $u_0$ — the source's renormalization factor of the whole network, fixed by the equation below.
> - $r_0$ — the source's input-layer mean squared readout, $\frac{1}{n} Y^\top K_0^{-1} Y$ with $K_0 = \sigma_w^2 G_{xx}$: the squared mean of the output weights that read the target labels directly from the input layer.
> - $Y$ — the $n \times c$ matrix of training labels, with $y_i^\top$ as its rows.

```quote
$$\langle K_{l}\rangle=\sigma^{2l}(1-\frac{1}{N})^{l}K_{0}+\frac{m_{l}}{N}YY^{\top}$$

(50)

where the amplitudes $m_{l}$ consist of the sum of the geometric
series with terms such as in Eq.49, yielding $m_{l}=\sigma^{2l}u_{0}^{-L}\left(\frac{u_{0}^{l}\sigma^{-2l}-1}{u_{0}\sigma^{-2}-1}\right)$(see
Appendix D and SM VA). Thus,
the correction term in Eq.50 encodes the output
task via the output similarity matrix $YY^{\top}$(and $u_{0}$).
In the following analysis and examples, we consider the regime $\sigma\ll 1$,
where the second term in Eq.50 becomes
evident compared to the first term. The shape of this correction is
the same in all layers; however, its relative strength compared to
the GP term increases with the depth of the layer (see Appendix D
and SM VB).
```

```figure
id: target-correction-in-the-proportional-limit
title: The target term of the average kernel over its Gaussian process term, against the sample-to-width ratio *α* = *n*/*m*
about: The two terms of Eq. (50) of Li and Sompolinsky 2021, in the symbols of the statement: the average kernel of layer *l* carries the Gaussian process term σ_w^(2*l*) (1 − 1/*m*)^*l* *G*_xx and the target term *b*_*l*/*m* *Y Y*^⊤, where *b*_*l* is the amplitude the source computes from the renormalization factor *u*₀, the solution of the source's Eq. (11), 1 − *u*₀/σ_w² = *α*(1 − *u*₀^−(*L*−1) *r*₀). The curve is that target term divided by the Gaussian process term at a fixed width *m*, which is of order one; it is not the finite-width correction of the kernel, which is of order one over the width. The sample-to-width ratio *α* = *n*/*m* is the only quantity that varies, with the labels held by *r*₀ and the input dimension out of the picture; the source's thermodynamic limit holds both *α* and the sample-to-input-dimension ratio fixed. Drawn for the controls *l*, *L* and *m* at σ_w = 0.3 and *r*₀ = 1, for *α* from 0.01 to 0.99. As *α* tends to 0, *u*₀ tends to σ_w², the value of the Gaussian process theory, and the ratio tends to 1/(m σ_w⁴ (1 − 1/m)), 1.247 at the default width; it falls towards the wide regime's edge *α* = 1, where it is finite, 0.37 at the defaults.
x: sample-to-width ratio *α* | 0.01 .. 0.99
y: target term over GP term | 0 .. 2.5
control: l | depth of the layer *l* | 1, 2, 3 | 1
control: m | width *m* | 20, 100, 1000 | 100
control: dl | number of layers *L* | 2, 3 | 2
let: sw = 0.3
let: r0 = 1
let: u0 = root(u,0.0001,100,1-u/sw^2-x*(1-u^-(dl-1)*r0))
let: b = sw^(2*l-2)*u0^-(dl-1)*(u0^l*sw^(-2*l)-1)/(u0*sw^-2-1)
series: target term over GP term | b/m/(sw^(2*l)*(1-1/m)^l)
rule: x = 1 | the wide regime's edge
```

## Derivation

In the source, Section II and Appendix A, by integrating the weights layer by layer from the readout backwards, each integration renormalizing the kernel of the layer below by an order parameter; Section V.1 and Appendix D give the layerwise kernel.

## Remarks

- The statement is the source's Eq. (50) divided by $\sigma_w^2$, because [[Posterior feature kernel of a Bayesian network]] does not include the prior variance in the kernel while the source's $K_l$ does. The source writes the width as `N`, the sample size as `P`, the weight variance as `\sigma` and the label vector as $Y$, and its `L` is the number of hidden layers, which is the wiki's $L-1$.
- The source calls the result exact in the thermodynamic limit, but the derivation is a mean-field integration of the weights rather than a proof; it is recorded here as heuristic. The source's Eqs. (6)–(10) and (13), from which Eq. (50) is built, hold only for $n/m < 1$: for $n/m > 1$ the hidden-layer kernel matrices have size $n$ and rank $m < n$, so they are not invertible, and the zero-temperature limit is subtle there. The source treats that narrow case separately in Section II.3, so this statement is restricted to $n < m$.
- The source notes that the leading term is the Gaussian process kernel and that the correction's relative strength grows with depth only in the regime $\sigma_w \ll 1$, where the second term is visible.
- The source states the result for a single output; its Eq. (51) gives the multiple-output version, where the correction is not simply proportional to $YY^\top$ but carries a matrix whose dominant mode is the one with the smallest eigenvalue of the input-layer readout covariance $R_0 = \frac{1}{n} Y^\top K_0^{-1} Y$, with $n$ the sample size. The proportionality to the target Gram matrix is thus a statement of the single-output case.
- The exponent of the leading term includes the factor $(1 - 1/m)^l$, which the source leaves in the formula; the account it gives of the leading-order agreement with the Gaussian process kernel is that the second-order statistics of the hidden-layer weights are their Gaussian process values to leading order in the width, and that their renormalization appears only in the corrections of order one over the width (Section V.1).