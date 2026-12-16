---
type: framework
summary: "Replacing a random resolvent by a deterministic matrix with the same traces, the step that gives formulas for ridge and random-feature regression at finite size."
home: "[[Frameworks]]"
prerequisites: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]", "[[Random features model]]"]
review: draft
---

> [!claim]
> In the proportional limit, the resolvent of a large sample covariance or feature Gram matrix is uniformly close, with high probability, to an explicit deterministic matrix built from the population covariance and one scalar Stieltjes transform, so traces of the resolvent converge to deterministic formulas.

**Deterministic equivalents** is the method of replacing a random resolvent, such as $(S - z I)^{-1}$ for a sample covariance matrix $S$, by a deterministic matrix whose normalized traces agree with those of the resolvent asymptotically. It produces typical-case, almost-sure limits rather than worst-case inequalities: the object is the limiting Stieltjes transform and the weighted traces built from it, not a bound valid at every finite size. The name appears in [[hachem2007deterministic]]; as that paper records, Girko had earlier proposed the matrix-valued deterministic equivalent in Chapter 7 of the reference it numbers [10], and Hachem, Loubaton and Najim extend it to deterministic perturbations satisfying (1.2) and prove that its normalized trace agrees asymptotically with the resolvent trace. The scalar weighted-trace form needed for statistical applications is made explicit by [[ledoit2009eigenvectors]], and the matrix form in weak operator sense, uniform down to regular spectral edges, is proved by [[knowles2014anisotropic]].

## The idea

### Resolvents and traces

For a symmetric matrix $S$ with eigenvalues $\lambda_1,\ldots,\lambda_p$, the normalized trace of its resolvent at a complex spectral parameter $z$ in the upper half plane is the [[Stieltjes transform of a measure|Stieltjes transform]] of the empirical measure of the eigenvalues:

$$\frac{1}{p}\operatorname{tr}\left(S - zI_p\right)^{-1} = \frac{1}{p}\sum_{j=1}^p \frac{1}{\lambda_j - z}.$$

The same transform evaluated with a weight gives more than the eigenvalue distribution. If $g$ is a function on the population covariance $\Sigma$, the weighted trace

$$\frac{1}{p}\operatorname{tr}\left[\left(S - zI_p\right)^{-1} g(\Sigma)\right]$$

measures how the sample eigenvectors are aligned with the population eigenvectors, and traces with products of resolvents appear in prediction risk. The linear algebra of ridge regression turns its test error into traces of exactly this kind, so a limit for weighted resolvent traces is a formula for the risk.

When the number of samples $n$ and the number of features $p$ grow together with $p/n \to \gamma$, the empirical spectrum of the sample covariance converges to a deterministic law, and the Stieltjes transform $s(z)$ of that law is determined by a fixed-point equation involving the population spectrum. The **Stieltjes transform** is the scalar object from which the deterministic approximation is built.

![[Stieltjes transform of a measure]]

The passage from the scalar law to the matrix approximation is the **deterministic equivalent**: for a separable sample covariance $Q = n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$, the resolvent $(Q - zI_p)^{-1}$ is approximated by a matrix built from $\Sigma$ and $s(z)$, and the companion Gram resolvent by a scalar multiple of the identity.

![[Deterministic equivalent of a resolvent]]

### Two strengths of approximation

The weakest form controls only normalized traces against bounded weights. For a sample covariance with independent design entries and a general population covariance, [[ledoit2009eigenvectors]] prove that every weighted trace with a bounded weight of finitely many discontinuities converges almost surely to an explicit integral against the limiting population spectrum and the limiting sample Stieltjes transform.

![[Deterministic equivalent of a weighted resolvent trace]]

The stronger form, called anisotropic in [[knowles2014anisotropic]], controls quadratic forms against any deterministic vector, or equivalently the matrix difference in weak operator sense. It uses a linearizing block matrix built from the data and the population covariance; the inverse of this block matrix has a block-diagonal deterministic equivalent. The local law then holds uniformly over spectral parameters whose imaginary part is not too small, with an error parameter that depends on the spectral scale.

![[Anisotropic local law for separable sample covariance matrices]]

The two forms answer different questions. A weighted trace of a resolvent is a scalar functional, suitable for risks and eigenvector overlaps; an anisotropic bound controls the resolvent as an operator between deterministic directions, which is needed when the deterministic equivalent is fed into a second random matrix construction, as in a deep random features model. A functional deterministic equivalent in the sense of [[schroder2023deterministic]] gives explicit error bounds for traces against deterministic test matrices, and is the form needed to iterate an approximation from one layer of a random features network to the next.

## A worked example

Ridge regression in a random-design linear model with a general population covariance is the clean case in which the weighted-trace limit directly gives the prediction risk ([[dobriban2015high]]). Let $X = Z\Sigma^{1/2}$ be the design and $y = X\beta + \varepsilon$ the labels, with a random coefficient vector of isotropic covariance and independent unit-variance noise. The ridge estimator at penalty $\lambda$ is $\hat\beta_\lambda = (X^\top X + \lambda n I_p)^{-1}X^\top y$. Its out-of-sample prediction risk, conditional on $X$, is the noise variance $1$ plus the squared distance between $\hat\beta_\lambda$ and $\beta$ in the metric of $\Sigma$; after expanding the squared error, it is a combination of the normalized trace of $\Sigma(\hat\Sigma + \lambda I_p)^{-1}$ and a term with two resolvents, where $\hat\Sigma = n^{-1}X^\top X$.

The first term is a weighted resolvent trace of the sample covariance, with weight $\Sigma$ and spectral parameter $-\lambda$; the second is its derivative with respect to the spectral parameter. Both are limits of the form that deterministic equivalents provide. The answer can be written compactly with the companion Stieltjes transform $v(z)$, which is related to the Stieltjes transform of the sample spectrum by a scalar fixed-point identity, so the risk depends on the population covariance only through $v$ and its derivative.

![[Asymptotic prediction risk of ridge regression with a general covariance]]

Two features of the result show what the framework buys. The optimal penalty $\lambda^\star = \gamma/\alpha^2$ does not depend on the population covariance, while the minimal risk does, through the companion Stieltjes transform evaluated at $-\lambda^\star$. The source uses the same weighted-trace limits to analyse regularized discriminant analysis and to identify a phase transition at $\gamma = 1$ for high signal-to-noise ratio, as well as an inaccuracy principle relating prediction and estimation error ([[dobriban2015high]]).

The same method reaches a nonlinear feature map through its linearization. For a random features layer with feature matrix $X_1 = \varphi(W_1 X_0/\sqrt{d})$, the feature covariance concentrates in linearized form around $\kappa_1^2 X_0^\top X_0/d + \kappa_\star^2 I_n$, the sum of a linear part along the input covariance and an isotropic residual, with coefficients read from the Gaussian projection of the activation. The deterministic equivalent of the random features Gram matrix and sample covariance is then stated against arbitrary deterministic test matrices, with an explicit stochastic-domination error bound.

![[Deterministic equivalent for a random features covariance]]

Because the bound depends only on the distance of the spectral parameter from the positive real axis and on the size, and because the transformed spectral parameter stays at least as far from the positive real axis, the argument can be applied layer by layer. That iteration is what turns the one-layer equivalence into deterministic equivalents for deep random features models ([[schroder2023deterministic]]).

## What it has explained

### Eigenvectors and shrinkage

For a sample covariance with general population covariance, the weighted trace of the resolvent in [[ledoit2009eigenvectors]] gives the asymptotic projection of each sample eigenvector onto each population eigenvector, and choosing the weight to be the population covariance itself gives the asymptotically optimal nonlinear shrinkage of the sample eigenvalues. The deterministic equivalent is exact in the proportional limit, not an approximation at fixed $n$ and $p$.

### Prediction risk with general covariance

The ridge regression risk of [[dobriban2015high]] is an almost-sure limit for every positive penalty, for a population covariance drawn from a general population spectral distribution, and it yields the optimal penalty in closed form. The same paper applies the trace-functional limits to regularized discriminant analysis, where the full population spectrum rather than the condition number controls the classification error.

### Random and deep random features

The deterministic equivalent of [[schroder2023deterministic]] gives an explicit error bound for arbitrary deterministic test matrices, not only for normalized traces, and iterates through the depth of a deep random features network. The paper uses it to prove Gaussian universality and a sharp asymptotic test-error formula for ridge regression in the well-specified deep random features model, and it identifies a depth-induced implicit regularization.

### The origin of the matrix form

[[hachem2007deterministic]] extends Girko's matrix-valued deterministic equivalent for random matrices with independent entries perturbed by a deterministic matrix, and proves that its normalized trace is itself a Stieltjes transform.

## Where it stops working

### It is an asymptotic limit, not a finite-sample bound

The scalar weighted-trace theorem of [[ledoit2009eigenvectors]] is an almost-sure convergence statement as $n$ and $p$ grow; it gives no rate and no non-asymptotic error bound. The anisotropic local law of [[knowles2014anisotropic]] does give an explicit high-probability error parameter, but it is still an asymptotic statement with a spectral parameter whose imaginary part is at least an inverse power of the size. The random features result of [[schroder2023deterministic]] is the most quantitative of the three, with a stochastic-domination bound of order $\delta^{-9}/\sqrt{n}$; even there the bound is one of stochastic domination, not an exact inequality at every realization, and it deteriorates sharply as the spectral parameter approaches the spectrum.

### It needs the spectrum under control

The weighted-trace limit of [[ledoit2009eigenvectors]] requires i.i.d. design entries with mean zero, unit variance and a bounded twelfth absolute central moment, and a population covariance whose limiting spectrum lies in a compact interval bounded away from zero. The anisotropic local law of [[knowles2014anisotropic]] needs all moments of the rescaled design entries uniformly bounded, a deterministic positive semidefinite covariance with uniformly bounded largest eigenvalue and with the fraction of its eigenvalues below a fixed positive cutoff at most a fixed constant strictly below one, and regularity of the spectral edges and bulk components. At a non-regular edge, or when the population covariance has mass accumulating at zero, these hypotheses are not satisfied and the deterministic equivalent is not guaranteed.

### The random features equivalence is restricted

For a random features layer, [[schroder2023deterministic]] needs Gaussian first-layer weights, a Lipschitz activation with zero Gaussian mean, a concentrated input Gram matrix, and a proportional growth regime for samples, input dimension and number of features. The error constant scales as a negative ninth power of the distance to the positive real axis, so the approximation is weakest near the spectrum. The equivalence is proved for one layer and then iterated for deep random features networks; it concerns the covariances and Gram matrices of the layers, not a network whose weights are trained. For general convex losses beyond ridge regression, the paper states the corresponding universality as a conjecture supported by numerical evidence, not as a theorem.

### It approximates matrices, not fitted predictors

A deterministic equivalent for the resolvent of a sample or feature covariance describes spectral functionals and quadratic forms of those matrices. It does not by itself say that two fitted predictors are close, nor does it cover a model in which the feature map or hidden weights are learned: in the random features application the first layer is frozen and random ([[schroder2023deterministic]]).

## Relation to other ideas

Deterministic equivalents are a core technique of [[Random matrix theory]] in the proportional regime of [[High-dimensional asymptotics]]. They give the explicit spectral limits behind exact learning curves for [[Linear regression]] and [[Random features model]], and they are the linear-algebraic input to results such as [[Double descent]]. The Gaussian universality statements of [[Gaussian equivalence]] ask a different question, replacing a nonlinear feature map by a matched Gaussian model; the random features deterministic equivalent of [[schroder2023deterministic]] is one route to proving such a universality for deep random features models.
