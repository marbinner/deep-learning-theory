---
type: result
summary: With width, input dimension and sample size growing together, the average hidden-layer kernel of a deep linear Bayesian network tends to the Gaussian process kernel and carries a target-dependent term of order one over the width.
rigor: heuristic
provenance: published
source: "[[li2021statistical]]"
locator: "Section V.1, Eq. (50)"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Proportional asymptotics]]", "[[Full-rank input Gram matrix]]"]
independent-of: ["target", "algorithm"]
quantity: ["[[Posterior feature kernel of a Bayesian network]]"]
about: ["[[Bayesian feature learning at finite width]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L$ layers, of which $L-1$ are hidden, all of a common width $m$, and a linear readout of one output, $c = 1$. Let every layer have [[Gaussian prior on the weights|independent Gaussian weights]] of variance $\sigma_w^2$, and let the biases be zero. Let the likelihood be the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$, and let $\beta \to \infty$, so that the posterior is the Gibbs measure on the parameters that fit the sample exactly. Let the sizes grow under [[proportional asymptotics]], with $n, d, m \to \infty$ and the ratio $n/m$ converging to a positive constant below one, the wide regime, and let the [[Full-rank input Gram matrix|input Gram matrix be invertible]].

Then the posterior average of the [[Posterior feature kernel of a Bayesian network|feature kernel]] of layer $l$ is

$$\bigl\langle K^{(l)} \bigr\rangle = \sigma_w^{2l}\Bigl(1 - \frac{1}{m}\Bigr)^{l} G_{xx} + \frac{b_l}{m} \, Y Y^\top + o\Bigl(\frac{1}{m}\Bigr),$$

where $G_{xx} = X X^\top / d$ is the $n \times n$ Gram matrix of the training inputs and $Y Y^\top$ is that of the training labels, and

$$b_l = \sigma_w^{2l-2} \, u_0^{-(L-1)} \, \frac{u_0^{l}\sigma_w^{-2l} - 1}{u_0\sigma_w^{-2} - 1},$$

with $u_0$ the renormalization factor of the source, the solution of

$$1 - \frac{u_0}{\sigma_w^2} = \frac{n}{m}\Bigl(1 - u_0^{-(L-1)} r_0\Bigr), \qquad r_0 = \frac{1}{n} \, Y^\top \bigl(\sigma_w^2 G_{xx}\bigr)^{-1} Y .$$

The first term tends to the kernel of the [[Neural network Gaussian process|Gaussian process]] at infinite width; at finite width the factor $(1-1/m)^l$ makes it depart from that kernel at order $1/m$. The second is of order $1/m$, is proportional to the target Gram matrix, and its size relative to the first grows with the depth $l$: it is the part of the kernel that carries the task.

> [!notation]
> - $G_{xx}$ — the $n \times n$ Gram matrix of the training inputs, $X X^\top / d$.
> - $u_0$ — the source's renormalization factor of the whole network, fixed by the equation below.
> - $r_0$ — the source's mean squared readout of the input layer: the squared norm of the readout weights that the labels give the input features.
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

## Derivation

In the source, Section II and Appendix A, by integrating the weights layer by layer from the readout backwards, each integration renormalizing the kernel of the layer below by an order parameter; Section V.1 and Appendix D give the layerwise kernel.

## Remarks

- The statement is the source's Eq. (50) divided by $\sigma_w^2$, because [[Posterior feature kernel of a Bayesian network]] does not include the prior variance in the kernel while the source's $K_l$ does. The source writes the width as `N`, the sample size as `P`, the weight variance as `\sigma` and the label vector as $Y$, and its `L` is the number of hidden layers, which is the wiki's $L-1$.
- The source calls the result exact in the thermodynamic limit, but the derivation is a mean-field integration of the weights rather than a proof; it is recorded here as heuristic. The source treats the narrow case $n > m$ separately (Section II.3), so this statement is restricted to $n < m$.
- The source notes that the leading term is the Gaussian process kernel and that the correction's relative strength grows with depth only in the regime $\sigma_w \ll 1$, where the second term is visible.
- The source states the result for a single output; its Eq. (51) gives the multiple-output version, where the correction is not simply proportional to $YY^\top$ but carries a matrix whose dominant eigenvalue corresponds to the mode of the input kernel with the smallest eigenvalue.
- The exponent of the leading term includes the factor $(1 - 1/m)^l$, so that even the first term departs from the Gaussian process kernel at order $1/m$.