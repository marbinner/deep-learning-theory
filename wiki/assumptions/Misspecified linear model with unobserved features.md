---
type: assumption
aliases: [Misspecified linear model, Linear model with unobserved features]
summary: The label is linear in features the learner observes and in features it does not, and the learner sees only the first.
axis: [data, target]
source: "[[hastie2022surprises]]"
locator: "Eqs. (19) and (20)"
models: ["[[Linear regression]]"]
review: draft
---

The training data are $n$ independent draws of a feature vector and a noise, and each feature vector is partitioned into an observed part in $\mathbb{R}^p$ and an unobserved part in $\mathbb{R}^q$. The two parts have a joint distribution of mean zero and an arbitrary covariance. The label is the sum of the two linear terms plus the noise written `\epsilon_i` in Eq. (19). The learner sees the observed part but not the unobserved part. A least squares estimator is fitted to the observed inputs and labels only.

> [!notation]
> - $\xi$ — a feature that enters the label and that the learner does not observe; $\xi_i$ is that of training example $i$.
> - $\gamma^\star$ — the coefficient vector of the unobserved features.
> - $q$ — the number of unobserved features.

```quote
$$\displaystyle\big((x_{i},w_{i}),\epsilon_{i}\big)\sim P_{x,w}\times P_{\epsilon},\quad i=1,\ldots,n,$$

(19)

$$\displaystyle y_{i}=x_{i}^{T}\beta+w_{i}^{T}\theta+\epsilon_{i},\quad i=1,\ldots,n,$$

(20)

where as before the random draws across $i=1,\ldots,n$ are independent. [...] We presume that $X$ is observed but $W$ is unobserved, and focus on the min-norm least squares estimator exactly as before in (4), from the regression of $y$ on $X$ (not the full feature matrix $[\,X\;W\,]$).
```


## Remarks

- The condition is *misspecification*: the target is linear in features that the estimator does not have. The well-specified case is recovered when $\gamma^\star = 0$, and is the setting of [[Linear model with additive noise]].
- The two parts of the setup are named together because the condition is joint: the label and the observed inputs are one draw from the same distribution, so the data and the target cannot be separated here.
- The target of this model is the conditional mean of the label given every feature, observed and unobserved, and not the part of the label that the observed features predict. The gap between the two is what [[Risk of minimum-norm least squares in a misspecified isotropic model]] calls the misspecification bias.
- The source writes the unobserved features as `w` and their coefficients as `\theta`; this note uses $\xi$ and $\gamma^\star$ for them, because `w` is the weight vector of a unit and `\theta` the parameters of a model in [[Notation for data and models|the wiki's notation]].
- A condition on how much of the signal the observed features carry is separate: [[Signal captured by the observed features]] defines that fraction and [[Signal captured by the observed features grows with the model size]] states how the source lets it grow with the number of observed features.
