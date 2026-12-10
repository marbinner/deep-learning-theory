---
type: model
summary: "Data whose covariance is the identity plus a few strong directions, the basic model of a signal in noise."
home: "[[Model systems]]"
prerequisites: ["[[Marchenko-Pastur law]]"]
frameworks: ["[[Random matrix theory]]"]
explains: []
review: draft
---

> [!claim]
> The spiked covariance model is the identity plus a few strong directions. In the proportional limit with more samples than variables, its sample covariance shows a sharp threshold: a spike below $1+\sqrt{\gamma}$ is invisible in the spectrum and undetectable by any test under a spherical prior, while a spike above it produces a sample eigenvalue outside the Marchenko–Pastur bulk and a sample eigenvector that is only partly aligned with the true direction.

The **spiked covariance model** is the standard signal-in-noise model of principal component analysis: the inputs are Gaussian with covariance $\Sigma = I_p + \sum_{j=1}^{r} (\rho_j - 1) u_j u_j^\top$, a rank-$r$ perturbation of the identity ([[donoho2018optimal]], Section 1.1). The directions $u_j$ are the spikes, the numbers $\rho_j - 1$ are their strengths, and the remaining $p-r$ directions carry variance one. When every $\rho_j = 1$ the model is pure noise and, in the proportional limit, the sample covariance follows the [[Marchenko-Pastur law]]; a spike is a direction whose population variance rises above that noise floor.

The model is where the **BBP phase transition** is stated: the change at $1+\sqrt{\gamma}$ that [[benaychgeorges2011eigenvalues]] name after Baik, Ben Arous and Péché. With more samples than variables, they prove that a population eigenvalue above that threshold produces a sample eigenvalue that leaves the bulk, and [[perry2018optimality]] show that under a spherical prior no test can detect a spike below it. The page states the eigenvalue and eigenvector limits for the Gaussian model, and the statistical optimality of the threshold for a uniformly random spike direction. Its eigenvalue and eigenvector limits are for more samples than variables, and it states no such limit for more variables than samples; it states no result for deep networks or for a correlated bulk.

## Definition

![[Spiked covariance model (definition)]]

The definition separates the three things a spike has: a direction $u_j$, a population eigenvalue $\rho_j$, and a strength $\rho_j - 1$. Only the strengths, the number of spikes and the aspect ratio enter the asymptotic formulas below; the directions are the unknown objects that principal component analysis tries to recover. The model is usually studied in [[Proportional asymptotics]], $p/n \to \gamma$, and the results on this page state the range of $\gamma$ in which each holds ([[donoho2018optimal]], Section 1.1).

The single-spike case is the one that carries the phase transition most clearly. Write $\Sigma = I_p + (\rho-1) u u^\top$ with one population eigenvalue $\rho > 1$ and one unit direction $u$. A value $\rho = 1$ is no spike at all, and the limit $\rho \to \infty$ is a noiseless direction. [[perry2018optimality]] randomize $u$ by drawing it uniformly from the unit sphere; that is the [[Spherical spike prior]] under which their detection lower bound is stated.

## Why theory uses it

- **The spectral quantities have closed limits.** The sample eigenvalue and the sample eigenvector's overlap with the spike have explicit limits in the proportional regime ([[benaychgeorges2011eigenvalues]], Section 3.2; [[donoho2018optimal]], Section 1.1); the detection threshold is the critical value $\rho = 1+\sqrt{\gamma}$ above which the top eigenvalue separates ([[perry2018optimality]], Section 5.1). A model in which the spectrum can be written down is the natural test case for a spectral method, and the formulas separate what the method can recover from what the noise hides.
- **It is the null model of PCA with one signal added.** The [[Marchenko-Pastur law]] is the spectrum of the unspiked model, and the spiked model is its finite-rank perturbation ([[donoho2018optimal]], Section 1.1; [[benaychgeorges2011eigenvalues]], Section 3.2).
- **The same spectrum appears in feature matrices.** One gradient step on the first layer of a two-layer network adds separated singular values to the feature matrix, one per polynomial degree of the activation, and the result that states this characterizes them as spikes ([[One gradient step adds a spike per degree to the feature matrix]]).
- **It states the statistical limit of a spectral method.** [[perry2018optimality]] compare the top eigenvalue's threshold with the best test, and show that for the spherical prior the two coincide. That makes the model a case in which the performance of PCA is not merely described but shown to be optimal at the detection threshold.

## What it reproduces

**The eigenvalue is biased upward, and above the threshold it separates.** [[benaychgeorges2011eigenvalues]] prove that the $j$-th sample eigenvalue converges to $\rho_j(1+\gamma/(\rho_j-1))$ when $\rho_j > 1+\sqrt{\gamma}$, and to the bulk edge $(1+\sqrt{\gamma})^2$ otherwise. The first formula is larger than $\rho_j$, so the sample spectrum overstates the strength of a spike; the excess does not vanish as $\rho_j$ grows. Below the threshold the formula is constant: the spike's sample eigenvalue is indistinguishable from the largest noise eigenvalue.

![[The sample eigenvalue of a spike leaves the bulk above the BBP threshold]]

**The eigenvector is inconsistent above the threshold and uninformative below it.** [[benaychgeorges2011eigenvalues]] prove that the squared overlap $|\langle u, v\rangle|^2$ converges to $c(\rho)^2 = (1-\gamma/(\rho-1)^2)/(1+\gamma/(\rho-1))$ above the threshold and to zero below it. The overlap is strictly below one at every finite $\rho$, so even a strong spike is not recovered exactly: the sample eigenvector lies on a cone around $u$, not on $u$ itself. At $\rho \to \infty$ the cone closes and $c(\rho)^2 \to 1$.

![[The sample eigenvector of a spike aligns with its direction only above the BBP threshold]]

**The threshold is statistical, not only a limitation of PCA.** For the [[Spherical spike prior]], [[perry2018optimality]] show that the spiked model is contiguous to the unspiked one when $\gamma > (\rho-1)^2$, so no test distinguishes them with error tending to zero. Combined with the eigenvalue result, this says that the BBP threshold is the detection threshold under that prior: below it no test succeeds, and above it the top eigenvalue does.

![[No test detects a spike below the BBP threshold under a spherical prior]]

## What it leaves out

- **The bulk is isotropic and Gaussian.** The formulas are for independent Gaussian inputs with covariance exactly $I_p$ on the non-spiked directions. A real covariance whose eigenvalues vary smoothly, or whose non-spiked directions are correlated, is outside the model: the sources state their limits for the isotropic bulk ([[benaychgeorges2011eigenvalues]], Section 3.2; [[donoho2018optimal]], Section 1.1).
- **The displayed formulas assume more samples than variables.** [[benaychgeorges2011eigenvalues]] work out the Wishart case for $c < 1$, which is $\gamma < 1$ here. When $p > n$ the sample covariance has an atom at zero, and the formulas of this page are not the ones that the source displays ([[benaychgeorges2011eigenvalues]], Section 3.2).
- **The number and strengths of the spikes are fixed.** The results are limits in which $r$ and the $\rho_j$ do not grow with $p$ and $n$. A spike whose strength vanishes, or a number of spikes that grows, is outside them ([[benaychgeorges2011eigenvalues]], Section 3.2; [[donoho2018optimal]], Section 1.1).
- **The results are asymptotic and say nothing about fluctuations.** The limits are almost sure, but the page does not state the fluctuations of the sample eigenvalue or a finite-sample rate ([[benaychgeorges2011eigenvalues]], Section 2).
- **Only one spike is covered by the eigenvector formula.** The eigenvalue result is stated for each spike, but the overlap formula displayed above is the single-spike case; for several spikes the source gives projections onto each perturbing eigenspace and zero onto the others, not the joint behaviour of the sample eigenvectors ([[benaychgeorges2011eigenvalues]], Theorem 2.7 and Section 3.2).
- **The model describes data, not training.** It fixes the covariance of the inputs and has no architecture, loss or optimizer, so a result about it is not a result about a deep network. The appearance of the same spectrum in a feature matrix, as in [[One gradient step adds a spike per degree to the feature matrix]], is a separate statement about that matrix.
- **The statistical lower bound is for the spherical prior.** [[perry2018optimality]] show that the threshold is not optimal in general: for Wigner models with non-Gaussian noise PCA is sub-optimal for detection (Theorem 4.8), and for the Wishart model with a sparse Rademacher or negative Rademacher spike an inefficient maximum-likelihood test can succeed below the spectral threshold (Section 5). The lower bound on this page is the spherical case.
- **The page does not state the optimal estimator of the covariance.** [[donoho2018optimal]] derive eigenvalue shrinkers that are asymptotically optimal for a family of losses, and the present page states only the spectral limits, not those shrinkage results.
