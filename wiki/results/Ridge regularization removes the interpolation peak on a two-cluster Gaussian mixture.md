---
type: result
summary: On the two-cluster Gaussian mixture, the classification error of the ridge-regularized empirical risk minimizer peaks at the interpolation threshold at small penalty, and the peak disappears as the penalty grows.
rigor: empirical
provenance: published
source: "[[mignacco2020role]]"
locator: "Section IV, Figure 2"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Proportional asymptotics]]", "[[Linear predictor]]", "[[Ridge penalty on the weights]]", "[[Exact minimizer of the training objective]]"]
unreported: [initialization]
shows: ["[[Double descent]]"]
quantity: ["[[Classification error]]"]
review: draft
---

Consider the two-cluster [[Gaussian mixture classification task]] with noise variance $\nu$, classified by a [[Linear predictor|linear predictor]] fitted as the [[Exact minimizer of the training objective|exact minimizer]] of the [[Ridge penalty on the weights|ridge-regularized]] empirical risk with penalty $\lambda$, in the limit [[Proportional asymptotics|in which the input dimension and the number of samples grow together]] with $d/n\to\gamma$. At small $\lambda$ the [[Classification error|classification error]] has a peak at the interpolation threshold: at $\gamma=1$ for the square loss, and at the value of $\gamma$ at which the data become linearly separable for the hinge and logistic losses. The source reports that the peak is smoothed and disappears as $\lambda$ grows, and that at large $\lambda$ the error reaches the Bayes-optimal value of [[The Bayes-optimal error of a two-cluster Gaussian mixture has a closed form|the task]] when the two clusters have the same size.

```quote
In Fig. 2 we depict the dependence of the generalization error on the regularization $\lambda$ for the symmetric $\rho=0.5$ case for the square, hinge and logistic loss. The curves at small regularization show the interpolation peak/cusp at $\alpha=1$ for the square loss and $\alpha^{*}$ for all the losses that are zero whenever the data are linearly separable. We observe a smooth disappearance of the peak/cusp as regularization is added, similarly to what has been observed in other models that present the interpolation peak [1, 15] in the case of the square loss. Here we thus show that a similar phenomena arises with the logistic and hinge losses as well; this is of interest as this effect has been observed in deep neural networks using a logistic/cross-entropy loss [12, 31]. In fact, as the regularization increases, the error gets better in this model with equal-size cluster, and one reaches the Bayes-optimal values for large regularization.
```

## Method

The source evaluates the fixed point of the system of its Theorems 1 and 2, which gives the generalization error of the ridge-regularized minimizer, for the square, hinge and logistic losses at noise variance `\Delta=1` and equal cluster sizes `\rho=0.5`, and plots the error against the ratio `\alpha=n/d` for several values of the penalty (Section IV, Figure 2). The curves are the evaluated formula, compared with the Bayes-optimal error in the same figure; the source shows no simulations there. The peak at `\alpha=1` for the square loss is where the number of equations equals the number of parameters; for the hinge and logistic losses the peak is at the separability threshold `\alpha^*` of the source's Proposition 2. The source reads the disappearance of the peak and the approach to the Bayes-optimal value at large penalty from these curves.

## Remarks

- **What the finding is about.** It concerns the penalty and not the optimizer: the curves are for the exact minimizer, so the effect is a property of the objective and not of gradient descent or stochastic gradient descent.
- **The peak of the square loss.** At $\gamma=1$ the number of parameters equals the number of samples and the square-loss problem is just determined, which is the usual location of the interpolation peak. For the hinge and logistic losses the peak sits at the separability threshold.
- **The limit of the claim.** The finding is read from the evaluated asymptotic formulas; the source does not prove that the peak disappears at every penalty, and it does not treat the three-cluster task here.
- **The source's symbols.** The source writes the ratio of samples to dimension as `\alpha` and the noise variance as `\Delta`; this note writes $\gamma=1/\alpha$ for the ratio of dimension to samples and $\nu$ for the noise variance.
