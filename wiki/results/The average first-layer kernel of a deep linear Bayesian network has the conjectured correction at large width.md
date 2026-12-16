---
type: result
summary: The posterior mean of the first hidden layer's feature kernel of a deep linear Bayesian network is the input Gram matrix plus a correction of order one over the width that carries the labels.
rigor: heuristic
provenance: published
source: "[[zavatoneveth2021scale]]"
locator: "Section IV, Eqs. (33)-(35), especially Eq. (34); Section V-A, Eq. (37)"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width to infinity with the sample size fixed]]", "[[Full-rank input Gram matrix]]"]
independent-of: ["target", "algorithm"]
quantity: ["[[Posterior feature kernel of a Bayesian network]]"]
supports: ["[[The finite-width correction to a hidden-layer observable has a prescribed form]]"]
about: ["[[Bayesian feature learning at finite width]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a depth-$L$ [[Deep linear network (definition)|deep linear Bayesian network]] with $L-1$ hidden layers of a common width $m$ and $c$ outputs, every hidden layer at least as wide as the output, $m \ge c$, so that no intermediate layer bottlenecks the end-to-end map, [[Gaussian prior on the weights|independent Gaussian weights]] of variance $m^{-1}$ in every layer, and the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$. Take as the hidden-layer observable $\mathcal{Z}$ one entry of the [[Posterior feature kernel of a Bayesian network|feature kernel]] of the **first** hidden layer on the training inputs, that is, one entry of

$$K = \frac{1}{m} X W^{(1)} W^{(1)\top} X^\top .$$

Assume the [[Full-rank input Gram matrix|input Gram matrix is invertible]], and let the widths grow together at a common scale with their ratios to it fixed, the sample fixed, as in [[width to infinity with the sample size fixed]].

Then the posterior mean of $K$ is, exactly at every width and every temperature of such a network — invertible input Gram matrix, no bottlenecked hidden layer,

$$\bigl\langle K \bigr\rangle = G_{xx} + \frac{1}{m}\, \mathbb{E}_{\mathcal{S} \sim \rho}\, \Delta_\mathcal{S} ,$$

where $G_{xx} = X X^\top / d$ is the input Gram matrix, $\mathcal{S}$ is the $c \times c$ scale matrix $W^{(L)} \cdots W^{(2)} W^{(2)\top} \cdots W^{(L)\top}$ of the weights above the first layer, $\rho$ is the law of $\mathcal{S}$ under the posterior — the prior law reweighted by the marginal likelihood of the labels — and $\Delta_\mathcal{S}$ is built from the labels and the Gram matrices alone: its entry at examples $i$ and $k$ is a quadratic form of the labels under $\Gamma_\mathcal{S}^{-1}$ minus a trace, with $\Gamma_\mathcal{S} = I + \beta\, G_{xx} \otimes \mathcal{S}$. For one output the correction simplifies to $\lambda_\star$ times the outer product of the mean training predictor $\beta G_{xx}\, \Gamma_{\lambda_\star}^{-1} y$ with itself minus $\beta\, G_{xx}\, \Gamma_{\lambda_\star}^{-1} G_{xx}$, with $y$ the column of labels and $\lambda_\star$ the scalar scale, the single entry of $\mathcal{S}$.

As $m \to \infty$ the law $\rho$ concentrates on $\mathcal{S} = I$ and the average may be evaluated at that saddle point, which gives, with $Y$ the $n$ labels of the one output and $\gamma = c/m$,

$$\bigl\langle K \bigr\rangle = G_{xx} + \gamma\, G_{xx}\, \Gamma^{-1} \bigl( Y Y^\top / c - \Gamma \bigr) \Gamma^{-1} G_{xx} + O(\gamma^2), \qquad \Gamma = K_\infty + (\beta \sigma_w^2)^{-1} I ,$$

with $K_\infty = G_{xx}$ the feature kernel of the first layer in the Gaussian process limit and $\sigma_w^2 = 1$; the source writes $\Gamma_\infty = G_{xx} + \beta^{-1} I$ and states the remainder as $O(\gamma^{-2})$ in the ratio $\gamma = c/m$; the wiki reads this as $O(m^{-2})$ at fixed output dimension. At the saddle point the correction reduces to the covariance of $\mathcal{Z}$ with the entries of the last hidden layer's kernel contracted with the label-dependent matrix $\sigma_w^{-2} \Gamma^{-1} (Y Y^\top / c) \Gamma^{-1} - \Gamma^{-1}$ of the conjecture, which the source says its result matches; at finite width the correction is the average over $\rho$ of $\Delta_\mathcal{S}$, which the source does not write as that covariance. The source notes that in the scalar-output setting the finite-width kernel is the average of the asymptotic correction over scales. This is the formula of [[The finite-width correction to a hidden-layer observable has a prescribed form]] for the entries of the first layer's kernel, reproduced from an exact finite-width identity by a saddle-point argument in $1/m$.

> [!notation]
> - $\mathcal{Z}$ — the hidden-layer observable: one entry of the feature kernel of the first hidden layer.
> - $\mathcal{S}$ — the scale matrix of the weights above the first layer, $W^{(L)} \cdots W^{(2)} W^{(2)\top} \cdots W^{(L)\top}$; the source writes it `L`.
> - $\rho$ — the law of the scale matrix under the posterior: the prior law times the marginal likelihood of the labels.
> - $\Delta_\mathcal{S}$ — the matrix whose average over $\rho$ is the correction; its entry at examples $i$ and $k$ is a quadratic form of the labels under $\Gamma_\mathcal{S}^{-1}$ minus a trace. The source writes it `\Delta_L`.
> - $\Gamma_\mathcal{S}$ — the matrix $I + \beta\, G_{xx} \otimes \mathcal{S}$ of the source's Eq. (10), which acts on the vectorized outputs.
> - $\Gamma$ — the matrix $K_\infty + (\beta\sigma_w^2)^{-1}$ times the identity, where $K_\infty$ is the kernel of the last hidden layer in the Gaussian process limit (in [[The finite-width correction to a hidden-layer observable has a prescribed form]]); for the first layer of a deep linear network $K_\infty = G_{xx}$ and $\sigma_w^2 = 1$.
> - $\lambda_\star$ — the scalar scale of the one-output case, the single entry of $\mathcal{S}$.
> - $\gamma$ — the ratio $c/m$ of the output dimension to the width.
> - $Y$ — the $n \times c$ matrix of training labels, with $y_i^\top$ as its rows (in [[The finite-width correction to a hidden-layer observable has a prescribed form]]); with one output it is the column of the labels.

```quote
As discussed in the Appendix, the required computation is straightforward as all integrals are Gaussian. [...] the posterior-averaged feature kernel can be expressed as [...]

As the shallow GP result is simply $\langle K\rangle=G_{xx}$, this yields a natural interpretation of the mean kernel of a finite-width deep $\ell$BNN as the GP kernel plus some correction. [...] As in the rest of the paper, we will assume that $G_{xx}$ is invertible, which requires that $n_{0}\geq p$. [...] Moreover, we can use this simple argument to recover the leading asymptotic correction to the average hidden layer kernel computed in our previous work [10]. As the expectation in (34) carries an overall factor of $1/n_{1}$, the leading correction is simply given by evaluating $\Delta_{L}$ at the saddle-point value of $L$; corrections to the saddle point at large but finite widths will lead subleading corrections to the kernel [31]. After some algebraic simplification, this yields [...]

where $\Gamma_{\infty}\equiv G_{xx}+I_{p}/\beta$. This matches the result of [10], and is consistent with the observation in §IV that the finite-width kernel in the scalar output setting is simply the average of the asymptotic correction over scales.
```

## Derivation

In the source, Section IV integrates the first layer's weights out of the posterior moment generating function of the feature kernel; all integrals are Gaussian, and the correction is the average over the posterior law $\rho$ of the scale matrix of the matrix $\Delta_\mathcal{S}$ of Eq. (33). Section V-A evaluates that average at its saddle point, the mode of the prior law of the scale matrix, which is the identity, in the limit where the widths grow at a fixed sample; the leading correction is then the value of $\Delta_\mathcal{S}$ at the identity, which after algebra is Eq. (37) and matches Eq. (9) of [[zavatoneveth2022representation]].

## Remarks

- The source writes the width as `n`, the first hidden layer's width as `n_1`, the sample as `p`, the output dimension as `n_d`, the input dimension as `n_0` and the inverse temperature as `\beta`. This note sets the width to $m$, the sample to $n$, the output dimension to $c$ and the input dimension to $d$, and renames the source's scale matrix `L` to $\mathcal{S}$ because the wiki reserves $L$ for the depth.
- The observable here is one entry of the feature kernel of the **first** hidden layer, which is what the source computes for technical convenience. For a deep linear network the prior average of every hidden layer's kernel equals its infinite-width value at any width ([[zavatoneveth2022representation]], Appendix C), so the prior term of the conjecture vanishes for every layer; the source's exact identity is for the first layer only; it does not compute the corrections of the deeper layers, for which Eq. (8) of [[zavatoneveth2022representation]] gives the leading term.
- The saddle point of Section V-A reproduces the conjectured formula but does not prove it: the expansion around the mode of the scale average is an asymptotic argument in $1/m$ that the source does not bound, and its remainder $O(\gamma^{-2})$ is written in the ratio $\gamma = c/m$ and is not a bound in $m$. The exact content at finite width is the closed form of Eq. (34), which holds at every width and every temperature; at low temperature the correction's leading matrix tends to the target Gram matrix minus the input Gram matrix times the inverse scale matrix (Eq. (36)), in the style of [[At low temperature the posterior kernel interpolates between the input and target Gram matrices]].
- The result is for deep **linear** networks with a Gaussian prior and a Gaussian likelihood, the setting of the conjecture; it says nothing about a nonlinear network, where the conjecture remains open. The source's prior variance per layer is `n_{\ell-1}^{-1}`, which matches the conjecture's normalization with the readout's $\sigma_w^2 = 1$; the source notes that general layer-dependent variances $\sigma_\ell^2/n_\ell$ can be absorbed into the definition of the input, so this normalization is a choice; the source keeps the likelihood's $\beta$ explicit and sets it to one in $\Gamma_\infty$ only by writing it as $G_{xx} + I_p/\beta$.
- The source also computes the average kernel in limits where the sample grows relative to the width (Section V-B) and the proportional limit of [[li2021statistical]] (Section V-C); those are outside the regime of the conjecture and are not statements about it.
