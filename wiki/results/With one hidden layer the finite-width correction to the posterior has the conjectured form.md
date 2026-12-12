---
type: result
summary: "With one hidden layer and a linear readout, the posterior mean of an average over the hidden units is its prior mean plus the conjectured covariance correction, up to a remainder of order one over the width squared."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-12"
assumes: ["[[Gaussian likelihood with an inverse temperature]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: ["data", "target", "algorithm"]
supports: ["[[The finite-width correction to a hidden-layer observable has a prescribed form]]"]
about: ["[[Bayesian feature learning at finite width]]"]
review: draft
---

Take a Bayesian network with one hidden layer of width $m$ and a linear readout, as in [[The finite-width correction to a hidden-layer observable has a prescribed form]]. Unit $j$ has the weights $w_j$, drawn independently from one prior distribution, and $a(w_j) \in \mathbb{R}^n$ is the vector of its activations at the $n$ training inputs; the [[Posterior feature kernel of a Bayesian network|feature kernel]] is $K = m^{-1} \sum_{j=1}^m a(w_j) a(w_j)^\top$, with mean $K_\infty = \mathbb{E} K$. The readout weights are independent $\mathcal{N}(0, \sigma_w^2)$, the output is $m^{-1/2}$ times their product with the activations, and the likelihood is Gaussian at inverse temperature $\beta > 0$, with $c$ outputs and the $n \times c$ matrix of labels $Y$. Let

$$\mathcal{Z} = \frac{1}{m} \sum_{j=1}^m z(w_j)$$

be a hidden-layer observable that averages a function $z$ of one unit's weights, such as an entry of the feature kernel, or of the kernel of the preactivations, at any two inputs. If $\mathbb{E} \lVert a(w) \rVert^{12} < \infty$ and $\mathbb{E} \lvert z(w) \rvert^3 < \infty$, then the posterior mean of $\mathcal{Z}$ is

$$\bigl\langle \mathcal{Z} \bigr\rangle = \mathbb{E}[\mathcal{Z}] + \frac{c}{2}\sum_{i,k=1}^{n}\Bigl[\sigma_w^{-2}\, \Gamma^{-1} \frac{Y Y^\top}{c} \Gamma^{-1} - \Gamma^{-1}\Bigr]_{ik} \operatorname{Cov}\bigl(\mathcal{Z}, K_{ik}\bigr) + O(m^{-2}),$$

with $\Gamma = K_\infty + (\beta \sigma_w^2)^{-1} I$, the mean and the covariance over the prior, and a constant in $O(m^{-2})$ that depends on the training set, $\beta$, $\sigma_w$ and the distribution of one unit's weights but not on $m$. The covariance is exactly $m^{-1} \operatorname{Cov}(z(w), a_i(w) a_k(w))$, so the correction is of order $1/m$ and what is left is of order $1/m^2$, and the prior mean $\mathbb{E}[\mathcal{Z}] = \mathbb{E}[z(w)]$ does not depend on the width. This is the formula of the conjecture, with a bound on its remainder, for every network with one hidden layer: the units may be of any kind and their prior any distribution with the two moments, a Gaussian prior on the weights and a polynomially bounded activation included.

> [!notation]
> - $a(w)$ — the vector of the activations of a hidden unit with weights $w$ at the $n$ training inputs; $a_i(w)$ is its entry at input $i$.
> - $z$ — the function of one unit's weights that the observable averages over the units.
> - $\mathcal{Z}$ — the hidden-layer observable: an average over the hidden units of a function of each unit's weights.
> - $c$ — the output dimension, the number of entries of a label.
> - $Y$ — the $n \times c$ matrix of training labels, with the labels as its rows.
> - $\Gamma$ — the matrix $K_\infty + (\beta \sigma_w^2)^{-1}$ times the identity.
> - $\Lambda(K)$ — the matrix $K + (\beta \sigma_w^2)^{-1} I$, so that $\Gamma = \Lambda(K_\infty)$.
> - $U(K)$ — in the proof, minus the logarithm of the marginal likelihood of the labels given the feature kernel, up to a constant.
> - $\Psi(K)$ — in the proof, the weight $\mathrm{e}^{-U(K)}$ that the labels give a feature kernel.
> - $\Delta$ — in the proof, the deviation $K - K_\infty$ of the feature kernel from its mean.
> - $\zeta$ — in the proof, the deviation $\mathcal{Z} - \mathbb{E}[\mathcal{Z}]$ of the observable from its mean.
> - $\gamma$ — in the proof, the number $(\beta \sigma_w^2)^{-1}$.
> - $C_3$ — in the proof, a bound on the third derivative of $\Psi$.
> - $r$ — in the proof, the order of a derivative.
> - $\mathrm{D}$ — in the proof, the derivative of a function of a matrix, applied to directions in its brackets.
> - $\varrho$ — in the proof, the remainder of the expansion of $\Psi$ to second order.

## Proof

**The readout integrated out.** Fix the hidden weights. Each of the $c$ outputs, as a vector of its values at the training inputs, is Gaussian with mean zero and covariance $\sigma_w^2 K$, and the likelihood is Gaussian with variance $\beta^{-1}$, so the marginal likelihood of the labels is proportional to $\det(\sigma_w^2 \Lambda(K))^{-c/2} \exp(-\operatorname{tr}(Y^\top \Lambda(K)^{-1} Y) / (2 \sigma_w^2))$. The posterior of the hidden weights therefore has a density proportional to their prior density times $\Psi(K) = \mathrm{e}^{-U(K)}$, with

$$U(K) = \frac{c}{2} \log \det \Lambda(K) + \frac{1}{2 \sigma_w^2} \operatorname{tr}\bigl( Y^\top \Lambda(K)^{-1} Y \bigr),$$

and since $\mathcal{Z}$ does not depend on the readout, $\langle \mathcal{Z} \rangle = \mathbb{E}[\mathcal{Z} \Psi(K)] / \mathbb{E}[\Psi(K)]$, the expectations over the prior of the hidden weights.

**Smoothness.** On the convex cone of positive semidefinite matrices, $\Lambda(K) \succeq \gamma I$. So $U(K) \ge (c n / 2) \log \gamma$ and $0 < \Psi(K) \le \gamma^{-cn/2}$. The $r$-th derivative of $\log \det \Lambda$ in a direction $\Delta$ is $(-1)^{r-1} (r-1)! \operatorname{tr}((\Lambda^{-1} \Delta)^r)$, at most $n (r-1)! (\lVert \Delta \rVert / \gamma)^r$ in absolute value, and that of $\operatorname{tr}(Y^\top \Lambda^{-1} Y)$ is $(-1)^r r! \operatorname{tr}(Y^\top (\Lambda^{-1} \Delta)^r \Lambda^{-1} Y)$, at most $r! \lVert Y \rVert^2 \lVert \Delta \rVert^r / \gamma^{r+1}$, with Frobenius norms. The derivatives of $\Psi$ are $\Psi$ times polynomials in those of $U$, so on the cone the third derivative of $\Psi$ in a direction $\Delta$ is at most $C_3 \lVert \Delta \rVert^3$ for a constant $C_3$. Both $K$ and $K_\infty$ lie in the cone, and so does the segment between them. Taylor's theorem along it gives, with $\Delta = K - K_\infty$ and $\Psi_0 = \Psi(K_\infty)$,

$$\Psi(K) = \Psi_0 - \Psi_0 \sum_{i,k} \frac{\partial U}{\partial K_{ik}}(K_\infty) \, \Delta_{ik} + \frac{1}{2} \mathrm{D}^2 \Psi(K_\infty)[\Delta, \Delta] + \varrho, \qquad \lvert \varrho \rvert \le C_3 \lVert \Delta \rVert^3 ,$$

where $\nabla U(K_\infty) = \frac{c}{2} \Gamma^{-1} - \frac{1}{2 \sigma_w^2} \Gamma^{-1} Y Y^\top \Gamma^{-1}$.

**Moments.** The deviations $\zeta$ and $\Delta$ are averages of the $m$ independent centred terms $z(w_j) - \mathbb{E} z(w)$ and $a(w_j) a(w_j)^\top - K_\infty$. Hence $\mathbb{E} \zeta = 0$, $\mathbb{E} \Delta = 0$, $\mathbb{E} \zeta^2 = O(m^{-1})$, $\mathbb{E} \lVert \Delta \rVert^2 = O(m^{-1})$ and $\mathbb{E}[\zeta \Delta_{ik}] = \operatorname{Cov}(\mathcal{Z}, K_{ik}) = m^{-1} \operatorname{Cov}(z(w), a_i(w) a_k(w))$. In $\mathbb{E}[\zeta \Delta_{ik} \Delta_{jl}]$ only the terms in which one unit appears three times have a non-zero mean, so it is $m^{-2}$ times a third moment of one unit, finite by Hölder's inequality from the two moment assumptions. By the moment inequality of Rosenthal for sums of independent centred terms, $\mathbb{E} \lVert \Delta \rVert^6 = O(m^{-3})$, which uses $\mathbb{E} \lVert a(w) \rVert^{12} < \infty$, and by the Cauchy-Schwarz inequality $\mathbb{E}[\lvert \zeta \rvert \lVert \Delta \rVert^3] \le (\mathbb{E} \zeta^2)^{1/2} (\mathbb{E} \lVert \Delta \rVert^6)^{1/2} = O(m^{-2})$.

**The two expectations.** Multiplying the expansion by $\zeta$ and taking expectations, the constant term drops out, the linear term gives the covariance, the quadratic term is $O(m^{-2})$ and so is the remainder:

$$\mathbb{E}[\zeta \Psi(K)] = - \Psi_0 \sum_{i,k} \frac{\partial U}{\partial K_{ik}}(K_\infty) \operatorname{Cov}(\mathcal{Z}, K_{ik}) + O(m^{-2}) .$$

Without the factor $\zeta$, the linear term drops out and $\mathbb{E}[\Psi(K)] = \Psi_0 + O(m^{-1})$, with $\Psi_0 > 0$. Since $\langle \mathcal{Z} \rangle - \mathbb{E}[\mathcal{Z}] = \mathbb{E}[\zeta \Psi(K)] / \mathbb{E}[\Psi(K)]$ and the first term above is $O(m^{-1})$,

$$\langle \mathcal{Z} \rangle - \mathbb{E}[\mathcal{Z}] = - \sum_{i,k} \frac{\partial U}{\partial K_{ik}}(K_\infty) \operatorname{Cov}(\mathcal{Z}, K_{ik}) + O(m^{-2}),$$

and $-\nabla U(K_\infty) = \frac{c}{2} \bigl[ \sigma_w^{-2} \Gamma^{-1} (Y Y^\top / c) \Gamma^{-1} - \Gamma^{-1} \bigr]$. $\square$

## Remarks

- [[zavatoneveth2022representation]] derives this case perturbatively in its Appendix H and says, in its conclusions, that its argument for the conjecture is not rigorous and gives no bound on the remainder. With one hidden layer the units are independent under the prior, and the marginal likelihood is a bounded smooth function of the feature kernel, so the expansion holds with a remainder of order $m^{-2}$, one order beyond the correction.
- The positive temperature matters: the bounds use $\Lambda(K) \succeq (\beta \sigma_w^2)^{-1} I$, and the constant grows as $\beta \to \infty$. The interpolating limit $\beta = \infty$ is not covered.
- In a network with more hidden layers, the units of the last hidden layer are not independent under the prior, since they share the layers below, and the prior mean of a kernel differs from its limit at order $1/m$. The conjecture for such networks is not settled here.
- A Monte Carlo check, written for this note: two training inputs $(1, 0)$ and $(0.6, 0.8)$ with the labels $1$ and $-1$, one output, units $\tanh(w^\top x)$ with $w \sim \mathcal{N}(0, I_2)$, $\sigma_w = \beta = 1$, and the off-diagonal entry of the feature kernel as the observable. The posterior mean was computed by weighting $4 \times 10^8 / m$ draws of the prior with $\Psi(K)$, and the prior moments from $2 \times 10^8$ draws of one unit. The difference of the posterior mean from the formula, times $m^2$, is $0.0092$, $0.0082$ and $0.0077$ at $m = 2$, $4$ and $8$, while the correction itself falls from $0.040$ to $0.010$; at larger widths the Monte Carlo error exceeds the remainder.
