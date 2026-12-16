---
type: result
summary: In the proportional regime with a single-index teacher, the conjugate kernel after fixed first-layer gradient steps has a spike whose limiting eigenvalue and label alignment match the Gaussian equivalent model.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2024nonlinear]]"
locator: "Theorem 5"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Single-index teacher with normalized smooth link]]", "[[Gaussian label noise]]", "[[Normalized smooth activation with nonzero mean derivative and zero mean second derivative]]", "[[Fixed number of first-layer gradient steps with fixed learning rates]]"]
uses: ["[[Conjugate kernel (definition)]]", "[[Gaussian surrogate model]]"]
supports: ["[[Conjecture on the spectrum and label alignment of the conjugate kernel after a small gradient step]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

Take isotropic Gaussian covariates in the proportional regime, a two-layer network with Gaussian initialization of both layers, and a normalized smooth activation satisfying [[Normalized smooth activation with nonzero mean derivative and zero mean second derivative]]. The labels are a single-index teacher with a normalized smooth link and [[Gaussian label noise]], and the second-layer weights stay at initialization while the first-layer weights take a fixed number $T$ of full-batch gradient steps on the [[Squared loss|squared loss]] at fixed learning rates satisfying [[Fixed number of first-layer gradient steps with fixed learning rates]]. Let $\eta$ be the sum of the learning rates $\eta_1,\ldots,\eta_T$, let $G\sim\mathcal{N}(0,1)$, and set
$$a_\varphi=\mathbb{E}[\varphi'(G)],\qquad c_q=\mathbb{E}[q'(G)],$$
where $\varphi$ is the activation and $q$ the teacher's link. With $\gamma_0=\lim m/d$ and $\gamma_1=\lim m/n$, define
$$\theta_1=a_\varphi\eta\sqrt{(\gamma_1/\gamma_0)(1+\sigma^2)+c_q^2},\qquad \theta_2=a_\varphi c_q\eta,$$
$$\lambda_1=a_\varphi^2\frac{(1+\theta_1^2)(\gamma_0+\theta_1^2)}{\theta_1^2}+1-a_\varphi^2,$$
where $\sigma^2$ is the variance of the Gaussian label noise. Let $z$ and $\chi$ be the functions defined by Eq. (2.7) of the source for the ratio $\gamma_1$ and the limiting measure of Theorem 5.

Then the [[Conjugate kernel (definition)|conjugate kernel]] matrix $A$ of the trained first-layer weights on the independent test sample has a spike eigenvalue if and only if
$$\theta_1>\gamma_0^{1/4}\qquad\text{and}\qquad z'(-1/\lambda_1)>0.$$
In this case,
$$\lambda_{\max}(A)\to\gamma_1^{-1}z(-1/\lambda_1)\quad\text{almost surely},$$
and the leading unit eigenvector $\hat u$ of $A$ satisfies
$$\frac{1}{\sqrt n}\lvert\tilde y^\top\hat u\rvert\to a_\varphi c_q\frac{\sqrt{z(-1/\lambda_1)\chi(-1/\lambda_1)}}{\lambda_1}\cdot\frac{\theta_2\sqrt{(\theta_1^4-\gamma_0)(\gamma_0+\theta_1^2)}}{\theta_1^3}>0\quad\text{almost surely}.$$

```quote
Suppose that Assumption 4 holds, and set
$\eta=\sum_{t=1}^{T}\eta_{t}$. Define

$$\theta_{1}=b_{\sigma}\eta\cdot\sqrt{(\gamma_{1}/\gamma_{0})(1+\sigma_{\varepsilon}^{2})+b_{\sigma_{*}}^{2}},\qquad\theta_{2}=b_{\sigma}b_{\sigma_{*}}\eta.$$

(2.14)

Let $z_{1}(\cdot)$ and $\varphi_{1}(\cdot)$ be defined by (2.7) with
$\gamma_{1}$ and $\nu_{0}=b_{\sigma}^{2}\otimes\rho^{\textnormal{MP}}_{\gamma_{0}}\oplus(1-b_{\sigma}^{2})$, and set

$$\lambda_{1}=b_{\sigma}^{2}\frac{(1+\theta_{1}^{2})(\gamma_{0}+\theta_{1}^{2})}{\theta_{1}^{2}}+1-b_{\sigma}^{2}.$$

Then $\boldsymbol{K}$ defined by (2.13) has a spike eigenvalue if and only
if $\theta_{1}>\gamma_{0}^{1/4}$ and $z^{\prime}(-1/\lambda_{1})>0$. In this case,
$\lambda_{\max}(\boldsymbol{K})\to\gamma_{1}^{-1}z(-1/\lambda_{1})$ a.s.,
and the leading unit eigenvector $\widehat{}\boldsymbol{u}\in\mathbb{R}^{n}$ of $\boldsymbol{K}$ satisfies

$$\frac{1}{\sqrt{n}}|\tilde{\boldsymbol{y}}^{\top}\widehat{}\boldsymbol{u}|\to b_{\sigma}b_{\sigma_{*}}\frac{\sqrt{z(-1/\lambda_{1})\varphi(-1/\lambda_{1})}}{\lambda_{1}}\cdot\frac{\theta_{2}\sqrt{(\theta_{1}^{4}-\gamma_{0})(\gamma_{0}+\theta_{1}^{2})}}{\theta_{1}^{3}}>0\text{ a.s.}$$
```

> [!notation]
> - $A$ — the conjugate kernel matrix of the trained first-layer weights on the independent test sample; the source writes it `\boldsymbol{K}`.
> - $\hat u$ — the leading unit eigenvector of $A$ when the spike exists; the source writes it `\widehat{\boldsymbol{u}}`.
> - $\tilde y$ — the vector of labels on the independent test sample; the source writes it `\tilde{\boldsymbol{y}}`.
> - $\gamma_0$ — the limiting ratio $m/d$; the source writes it `N/d`.
> - $\gamma_1$ — the limiting ratio $m/n$; the source writes it `N/n`.
> - $a_\varphi$ — the mean derivative of the activation at a standard normal argument; the source writes it `b_{\sigma}`.
> - $c_q$ — the mean derivative of the teacher's link at a standard normal argument; the source writes it `b_{\sigma_{*}}`.
> - $\theta_1$ and $\theta_2$ — the signal-strength parameters defined in Eq. (2.14) of the source; the source writes them `\theta_{1}` and `\theta_{2}`.
> - $\lambda_1$ — the location parameter defined in Theorem 5 of the source.
> - $z$ — the first function defined by Eq. (2.7) of the source for the ratio $\gamma_1$ and the measure of Theorem 5.
> - $\chi$ — the second function defined by Eq. (2.7) of the source; the source writes it `\varphi_1` and then `\varphi`.

## Proof

The source proves Theorem 5 in Appendix F. Proposition 35 replaces the trained first-layer weight matrix by its rank-one Gaussian approximation, Lemma 36 shows the required approximate orthonormality of its columns, and Lemma 37 compares the covariance of the nonlinear test features with its linear equivalent. Applying the general nonlinear spiked covariance theorem (Theorem 12(a,c)) to this approximation gives the spike condition, the limiting largest eigenvalue and the eigenvector overlap; Weyl's inequality and the Davis–Kahan theorem transfer them to the conjugate kernel, and the Gaussian integration-by-parts approximation of the link confirms the final positive constant.

## Remarks

- The source states in Section 2.2 that this is an affirmative verification of [[Conjecture on the spectrum and label alignment of the conjugate kernel after a small gradient step]]. As stated, Theorem 5 proves the spike eigenvalue and the alignment of its leading eigenvector with the test labels under the conditions above; it does not prove the conjecture's claim that all singular values of the trained feature matrix agree with those of the Gaussian equivalent matrix, nor that the rest of the spectrum agrees. It therefore supports rather than settles the conjecture.
- The theorem allows a fixed number $T$ of first-layer gradient steps at fixed learning rates and a single-index teacher with Gaussian label noise; the conjecture of [[ba2022highdimensional]] is stated for one small step and a Lipschitz teacher with sub-Gaussian noise, not necessarily single-index. The activation and link here also satisfy unit Gaussian variance, bounded first two derivatives, and zero mean second derivative, which is a different set of conditions from the oddness and bounded third derivative assumed there.
- The source writes the width as `N`, the activation as `\sigma` and the teacher's link as `\sigma_*`; this note writes $m$, $\varphi$ and $q$, following the wiki's notation. The source's `z_1` and `\varphi_1` in the statement of Theorem 5 are written $z$ and $\chi$ here to avoid conflict with the activation $\varphi$.
- The source's numerical illustration in Figure 3 compares the predicted spike location and label alignment with simulations for the error-function activation and link, and for a hyperbolic-tangent activation with a softplus link; it is an illustration rather than a proof of the theorem.
