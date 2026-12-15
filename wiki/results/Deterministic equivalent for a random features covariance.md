---
type: result
summary: Traces of the sample covariance and Gram resolvents of one random features layer against deterministic test matrices are approximated by explicit deterministic quantities with an explicit high-probability error bound.
rigor: proved
kind: proposition
provenance: published
source: "[[schroder2023deterministic]]"
locator: "Proposition 3.1"
assumes: ["[[Concentrated input Gram matrix]]", "[[Lipschitz activation with zero Gaussian mean]]", "[[Gaussian first-layer weights]]", "[[Proportional growth of samples inputs and features]]"]
independent-of: [target, objective, algorithm]
uses: ["[[Stieltjes transform of a measure]]"]
about: ["[[Deterministic equivalents]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
review: draft
---

Let $X_0 \in \mathbb{R}^{d \times n}$ have columns the training inputs, let the first-layer weight matrix $W_1 \in \mathbb{R}^{m \times d}$ have independent standard normal entries, and let the scalar activation $\varphi$ be Lipschitz and centered under the Gaussian pre-activation distribution, as in the assumptions. Form the feature matrix

$$X_1 = \varphi\!\left(\frac{W_1 X_0}{\sqrt{d}}\right) \in \mathbb{R}^{m \times n},$$

with activation applied entrywise. Let $r_1 > 0$ be the constant approached by the normalized input Gram matrix, and define

$$\kappa_1 = \frac{1}{r_1}\,\mathbb{E}_{\xi \sim \mathcal{N}(0, r_1)}\!\left[\xi\,\varphi(\xi)\right], \qquad \kappa_\star = \sqrt{\mathbb{E}_{\xi \sim \mathcal{N}(0, r_1)}\!\left[\varphi(\xi)^2\right] - r_1\kappa_1^2},$$

$$\Sigma_{\mathrm{lin}} = \kappa_1^2\,\frac{X_0^\top X_0}{d} + \kappa_\star^2 I_n .$$

Let $\mu$ be the empirical spectral distribution of $\Sigma_{\mathrm{lin}}$ and let $\hat s(\zeta)$ be the Stieltjes transform of the free multiplicative convolution of $\mu$ with the Marchenko–Pastur distribution of aspect ratio $n/m$, and set

$$\nu(\zeta) = \frac{n-m}{n \zeta} + \frac{n}{m}\,\hat s(\zeta), \qquad \widehat{M}(\zeta) = -\frac{1}{\zeta}\left(\nu(\zeta)\Sigma_{\mathrm{lin}} + I_n\right)^{-1}.$$

For any deterministic matrix $A$ of compatible size, write $\langle A\rangle$ for the normalized trace of a matrix $A$ over its dimension, and let $\delta$ be the distance from $\zeta$ to the nonnegative real axis. Then for every $\zeta$ outside the nonnegative real axis, with stochastic domination in the sense of the source,

$$\left|\left\langle A\!\left[\left(\frac{X_1^\top X_1}{m} - \zeta I_n\right)^{-1} - \widehat{M}(\zeta)\right]\right\rangle\right| \prec \frac{\langle A A^\top \rangle^{1/2}}{\delta^9 \sqrt{n}},$$

and

$$\left|\left\langle A\left(\frac{X_1 X_1^\top}{m} - \zeta I_m\right)^{-1}\right\rangle - \langle A\rangle\, \nu(\zeta)\right| \prec \frac{\langle A A^\top \rangle^{1/2}}{\delta^9 \sqrt{n}}.$$

The deterministic equivalents are the matrix $\widehat{M}(\zeta)$ for the sample covariance resolvent and the scalar $\nu(\zeta)$ for the Gram resolvent; the same concentration holds for the next layer after replacing $X_0$ by $X_1$ and $r_1$ by the corresponding limit constant.

```quote
#### Proposition 3.1 (Deterministic equivalent for RF) .

For any deterministic $A$ and Lipschitz-continuous activation function $\sigma_{1}$, under the assumptions above, we have that, for any $z\in\mathbf{C}\setminus\mathbb{R}_{+}$

$$\left|\left\langle A\Bigl[\Bigl(\frac{X_{1}^{\top}X_{1}}{k_{1}}-z\Bigr)^{-1}-\widehat{M}(z)\Bigr]\right\rangle\right|\prec\frac{\langle AA^{\ast}\rangle^{1/2}}{\delta^{9}\sqrt{n}},$$

and

$$\left|\left\langle A\Bigl(\frac{X_{1}X_{1}^{\top}}{k_{1}}-z\Bigr)^{-1}\right\rangle-\langle A\rangle\widetilde{m}(z)\right|\prec\frac{\langle AA^{\ast}\rangle^{1/2}}{\delta^{9}\sqrt{n}},$$

where $\delta\coloneqq\operatorname{dist}(z,\mathbb{R}_{+})$,

$$\begin{split}-z\widehat{M}(z)&\coloneqq\Bigl(\widetilde{m}(z)\Sigma_{\mathrm{lin}}+I\Bigr)^{-1},\\
\Sigma_{\mathrm{lin}}&\coloneqq(\kappa_{1}^{1})^{2}\frac{X_{0}^{\top}X_{0}}{d}+(\kappa_{\ast}^{1})^{2}I,\end{split}$$

(12)

and

$$\widehat{m}(z):=m_{\mu(\Sigma_{\mathrm{lin}})\boxtimes\mu_{\mathrm{MP}}^{n/k_{1}}}(z),\quad\widetilde{m}(z)=\frac{n-k_{1}}{nz}+\frac{n}{k_{1}}\widehat{m}(z).$$

Furthermore, Assumption (11) holds true with $X_{0},r_{1}$ replaced by $X_{1},r_{2}$, respectively, and we have that $\dist(-1/\widetilde{m}(z),\mathbb{R}_{+})\geq\operatorname{dist}(z,\mathbb{R}_{+})$.
```

> [!notation]
> - $X_0$ — the matrix whose columns are the training inputs, in $\mathbb{R}^{d \times n}$.
> - $W_1$ — the first-layer weight matrix, in $\mathbb{R}^{m \times d}$, with independent standard normal entries.
> - $X_1$ — the feature matrix $\varphi(W_1 X_0/\sqrt{d})$, in $\mathbb{R}^{m \times n}$.
> - $\kappa_1$ — the linear Hermite coefficient of the activation at variance $r_1$; the source writes it `\kappa_1^1`.
> - $\kappa_\star$ — the residual standard deviation of the activation at variance $r_1$; the source writes it `\kappa_\ast^1`.
> - $\Sigma_{\mathrm{lin}}$ — the linearized covariance $\kappa_1^2 X_0^\top X_0/d + \kappa_\star^2 I_n$.
> - $r_1$ — the positive constant approached by the normalized input Gram matrix.
> - $\mu$ — the empirical spectral distribution of $\Sigma_{\mathrm{lin}}$.
> - $\hat s(\zeta)$ — the Stieltjes transform of the free multiplicative convolution of $\mu$ with the Marchenko–Pastur law of aspect ratio $n/m$; the source writes it $\widehat{m}(z)$.
> - $\nu(\zeta)$ — the companion Stieltjes transform $(n-m)/(n\zeta) + (n/m)\hat s(\zeta)$; the source writes it $\widetilde{m}(z)$.
> - $\widehat{M}(\zeta)$ — the deterministic equivalent matrix of the sample covariance resolvent.
> - $A$ — a deterministic matrix of compatible size.
> - $\delta$ — the distance from $\zeta$ to the nonnegative real axis.
> - $\zeta$ — the complex spectral parameter outside the nonnegative real axis.

## Proof

In the source, Appendix A, by concentration of measure and a Hermite expansion of the Lipschitz activation, with the Gram matrix concentration carried to the next layer.

## Remarks

- The source writes the number of features as `k_1`, the linear coefficient as `\kappa_1^1`, the residual coefficient as `\kappa_\ast^1`, and the two Stieltjes transforms as `\widehat{m}` and `\wc{m}`. This note writes $m$, $\kappa_1$, $\kappa_\star$, $\hat s$ and $\nu$ for them.
- The error bound is explicitly quantitative: the stochastic domination has a factor $\delta^{-9}/\sqrt{n}$, so it deteriorates sharply as the spectral parameter approaches the positive real axis. The source records that the distance of the transformed spectral parameter to the positive real axis is at least the original distance, which is what lets the bound be iterated through layers.
- The proposition concerns the feature covariance and Gram matrices only; the target, loss and estimator do not enter, which is why they are listed under `independent-of`.
