---
type: definition
kind: procedure
aliases: [Laplace's method for a posterior, Second-order posterior approximation]
summary: The Gaussian centred at the maximum a posteriori parameters whose covariance is the inverse of the Hessian of the negative log posterior there.
source: "[[daxberger2021laplace]]"
locator: "Section 2 and Appendix A.1"
review: draft
---

Let $\mathcal{D}$ be a training set of $n$ examples and $\mathbb{P}(\theta)$ a prior over the parameters $\theta \in \mathbb{R}^p$ with a twice differentiable log density, and let the posterior be

$$\mathbb{P}(\theta \mid \mathcal{D}) = \frac{1}{Z} \, \mathbb{P}(\mathcal{D} \mid \theta) \, \mathbb{P}(\theta), \qquad Z = \int \mathbb{P}(\mathcal{D} \mid \theta) \, \mathbb{P}(\theta) \, \mathrm{d}\theta ,$$

with the intractable normalizing constant $Z$. Write $\mathcal{L} = -\log \mathbb{P}(\mathcal{D} \mid \theta) - \log \mathbb{P}(\theta)$ and let $\hat\theta$ be a local maximum of the log posterior, an [[maximum a posteriori estimate]]. Expanding $-\log \mathbb{P}(\theta \mid \mathcal{D})$ to second order around $\hat\theta$ and integrating the resulting Gaussian gives the **Laplace approximation** of the posterior,

$$\mathbb{P}(\theta \mid \mathcal{D}) \approx \mathcal{N}\bigl(\theta; \hat\theta, \Sigma_{\mathrm{post}}^{-1}\bigr), \qquad \Sigma_{\mathrm{post}} = \Lambda^{-1}, \qquad \Lambda = -\nabla^2_\theta \log \mathbb{P}(\theta \mid \mathcal{D}) \big|_{\hat\theta},$$

and the same expansion gives the marginal likelihood

$$Z \approx \mathbb{P}(\mathcal{D} \mid \hat\theta) \, \mathbb{P}(\hat\theta) \, \frac{(2\pi)^{p/2}}{\sqrt{\det \Lambda}} .$$

> [!notation]
> - $Z$ — the marginal likelihood or evidence, the probability of the training set under the prior.
> - $q$ — the product of the likelihood and the prior at the parameters, the unnormalized posterior.
> - $\Sigma_{\mathrm{post}}$ — the covariance of the Gaussian approximation of the posterior.
> - $\Lambda$ — the Hessian of the negative log posterior at the maximum a posteriori parameters.

```quote
$$p(\theta\,|\,\mathcal{D}):=\frac{1}{\int p(\mathcal{D}\,|\,\theta)p(\theta)\,d\theta}p(\mathcal{D}\,|\,\theta)p(\theta)=:\frac{1}{Z}h(\theta)$$

(1)

Our goal is to approximate this distribution with a Gaussian arising from the Laplace approximation. [...] Taylor-expanding $\log h$ around $\theta_{\text{MAP}}$ up to the second order yields

$$\log h(\theta)\approx h(\theta_{\text{MAP}})-\frac{1}{2}(\theta-\theta_{\text{MAP}})^{\top}\varLambda\,(\theta-\theta_{\text{MAP}}),$$

(2)

where $\varLambda:=-\nabla^{2}\log h(\theta)|_{\theta_{\text{MAP}}}$ is the negative Hessian matrix of the log-joint in (1), evaluated at $\theta_{\text{MAP}}$. [...] Similar to its original formulation, here we again obtain a (multivariate) Gaussian integral, the analytic solution of which is readily available:

$\displaystyle Z$
$\displaystyle\approx\exp(\log h(\theta_{\text{MAP}}))\int\exp\left(-\frac{1}{2}(\theta-\theta_{\text{MAP}})^{\top}\varLambda\,(\theta-\theta_{\text{MAP}})\right)\,d\theta$

(3)

$\displaystyle=h(\theta_{\text{MAP}})\frac{(2\pi)^{\frac{d}{2}}}{(\det\varLambda)^{\frac{1}{2}}}.$

Plugging the approximations (2) and (3) back into the expression of $p(\theta\,|\,\mathcal{D})$, we obtain

$$p(\theta\,|\,\mathcal{D})=\frac{1}{Z}h(\theta)\approx\frac{(\det\varLambda)^{\frac{1}{2}}}{(2\pi)^{\frac{d}{2}}}\exp\left(-\frac{1}{2}(\theta-\theta_{\text{MAP}})^{\top}\varLambda\,(\theta-\theta_{\text{MAP}})\right),$$

(4)

which we can immediately identify as the Gaussian density $\mathcal{N}(\theta\,|\,\theta_{\text{MAP}},\varSigma)$ with mean $\theta_{\text{MAP}}$ and covariance matrix $\varSigma:=\varLambda^{-1}$.
```

## Remarks

- The Hessian is the sum of the Hessian of the log prior and the Hessian of the negative log likelihood at $\hat\theta$, and the second scales with the square of the number of parameters, so it cannot be formed for a network of any size; every variant of the approximation differs in the matrix it puts in place of it (see [[Bayesian deep learning]]).
- The prior enters only through its curvature at $\hat\theta$: with the weight decay of [[maximum a posteriori estimate]], a centred Gaussian prior of standard deviation $\varrho$, the prior contributes the constant $-\varrho^{-2} I$.
- The source applies the expansion to $\mathcal{L}$ and identifies the Gaussian by matching the integral, in Appendix A.1, where the number of parameters is written $d$ and not $p$, and the product of the likelihood and the prior, which this wiki calls $q$, is written `h`.