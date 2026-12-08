---
type: phenomenon
aliases: [Deep double descent, Model-wise double descent, Epoch-wise double descent, Sample-wise non-monotonicity]
summary: Test error peaks where a model just manages to fit its training data, then falls again as the model grows further.
home: "[[Generalization]]"
prerequisites: ["[[Bias-variance decomposition]]", "[[Interpolation]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]", "[[Random features model]]"]
status: partial
review: draft
---

> [!claim]
> When a model is made large enough to fit its training data exactly, test error does not keep rising as the classical U-shaped curve predicts. It peaks at that point, the *interpolation threshold*, and then falls again as the model grows.

**Double descent** is the name that [[belkin2019reconciling]] gave to the shape of the test-error curve as a function of model capacity. Below the interpolation threshold the curve is the textbook one: error falls as the model becomes able to represent the signal, then rises as it starts to fit noise. At the threshold, where the model has just enough capacity to fit the training set exactly, the error peaks. Beyond it the error falls a second time. The curve joins two pictures that had seemed incompatible: the [[bias-variance decomposition|bias–variance trade-off]] of classical statistics, and the practice of training very large networks to zero training error.

```widget
id: double-descent-random-features
```

## The phenomenon

Three versions of the curve are reported. They are one effect seen along different axes ([[nakkiran2021deep]]).

- **Model-wise.** Fix the training set and grow the model. Test error peaks near the smallest model that reaches zero training error.
- **Epoch-wise.** Fix a sufficiently large model and train for longer. Test error can fall, rise and fall again as a function of training time.
- **Sample-wise.** Fix the model and add training data. In a range around the threshold, more data makes test error *worse*, because adding data moves the threshold towards the model.

> [!empirical] Deep double descent ([[nakkiran2021deep]])
> For convolutional and residual networks on image classification, and for transformers on translation, test error as a function of width peaks near the width at which training error first reaches about zero, and then falls. The peak is most pronounced when label noise is added. The same shape appears as a function of the number of epochs, and there are regimes in which training on more samples, even four times as many, hurts test performance.

## The smallest model that shows it

Take linear regression and let the number of features grow. There are $n$ training points $(x_i, y_i)$ with $x_i \in \mathbb{R}^p$ and $y_i = x_i^\top \beta + \varepsilon_i$, where the noise has variance $\sigma^2$ and the signal has strength $\lVert \beta \rVert^2 = r^2$. Fit by least squares, and when many parameter vectors fit exactly ($p > n$) take the one of smallest norm, $\hat\beta = X^{+} y$ (see [[Pseudoinverse and least squares]]). This is also the solution that gradient descent reaches from zero initialization ([[Minimum-norm interpolation]]).

> [!theorem] Risk of minimum-norm least squares with isotropic features ([[hastie2022surprises]])
> Let the features have independent entries with mean zero and variance one, under a mild moment condition, and let $n, p \to \infty$ with $p/n \to \gamma$. The excess risk $\mathbb{E}\,(x^\top \hat\beta - x^\top \beta)^2$ on a new point, conditional on the training inputs, converges almost surely to
> $$R(\gamma) = \begin{cases} \sigma^2 \dfrac{\gamma}{1-\gamma} & \gamma < 1, \\[2ex] r^2 \left(1 - \dfrac{1}{\gamma}\right) + \sigma^2 \dfrac{1}{\gamma - 1} & \gamma > 1. \end{cases}$$

Each part of the formula can be read directly.

- **Below the threshold** ($\gamma < 1$) the model is correctly specified and the estimator is unbiased, so all of the error is variance. It grows without bound as $\gamma \to 1$.
- **Above the threshold** ($\gamma > 1$) the variance term $\sigma^2 / (\gamma - 1)$ *falls* as parameters are added. A bias term appears, because $n$ equations determine only an $n$-dimensional projection of $\beta$, which holds a fraction $1/\gamma$ of the signal.
- **At the threshold** the risk diverges.

The divergence has a simple origin. Label noise enters $\hat\beta$ through the inverses of the non-zero singular values of $X$. By the [[Marchenko-Pastur law]], the non-zero eigenvalues of $X^\top X / n$ fill the interval from $(1 - \sqrt{\gamma})^2$ to $(1 + \sqrt{\gamma})^2$, and the lower edge reaches zero exactly at $\gamma = 1$. A square design matrix is almost singular: there is a single parameter vector that fits the data, and it has to amplify the noise enormously to do so.

> [!warning] What this model leaves out
> Every feature carries signal and the model is correctly specified at every size, so there is no first descent: below the threshold the risk only rises. And although the risk falls beyond the peak, it tends to $r^2$, the risk of predicting zero, as $\gamma \to \infty$. The full curve, with a first descent and a second descent, needs a model in which adding parameters also improves the approximation of the target. The misspecified linear model analysed in the same paper is one, and the [[random features model]] is another ([[mei2022generalization]]).

## Why the error comes back down

Past the threshold, infinitely many parameter vectors fit the training data exactly, and the outcome depends on which one the training algorithm returns. Gradient descent on least squares returns the one of minimum norm (see [[Implicit bias of gradient descent]]). As parameters are added, the norm needed to fit the data falls: the fit to the noise is spread over many directions, each of which matters little for prediction. For linear regression, [[bartlett2020benign]] characterize when the minimum-norm interpolant predicts almost as well as possible: the number of directions that are unimportant for prediction must significantly exceed the sample size. This is [[benign overfitting]], and it requires [[overparameterization]].

The peak itself is a variance effect, and the variance has more than one source.

> [!heuristic] Which variance makes the peak ([[dascoli2020double]])
> In random features regression, a replica calculation splits the test error into a bias and three variances: from the sampling of the data, from the label noise, and from the random initialization of the features. The bias has a phase transition at the interpolation threshold and is constant beyond it. The peak, and the decrease that follows it, come from the label-noise and initialization variances. Averaging the outputs of $K$ independently initialized models suppresses them, and as $K \to \infty$ the test error is constant beyond the threshold.

## How robust is it?

The peak belongs to models that are trained to interpolate without regularization. Standard practice removes or shrinks it.

> [!theorem] Optimal ridge regularization removes the peak in linear models ([[nakkiran2021optimal]])
> For certain linear regression models with isotropic data, ridge regression with an optimally tuned penalty has test risk that is monotone in the sample size and in the model size.

The same paper reports that tuned $\ell_2$ regularization also mitigates double descent empirically in more general models, including neural networks. Ensembling has a similar effect, as the calculation of [[dascoli2020double]] above shows. A well-tuned training pipeline may therefore show no peak at all.

The peak is also older than its name. [[advani2020high]], in a preprint from 2017, found in high-dimensional linear models that overtraining is worst when the effective number of free parameters equals the number of samples, and can be reduced by making the network either smaller or larger. [[loog2020brief]] point to still earlier observations of a peak where the number of features equals the number of samples.

## What is not understood

The theorems above concern linear models and models with fixed features. For networks that learn their features there is no comparable theory, and the organizing statement is a conjecture.

> [!conjecture] Generalized double descent ([[nakkiran2021deep]])
> Define the *effective model complexity* of a training procedure as the largest number of samples on which it reaches approximately zero training error. If this number is well below or well above the number of training samples, a change to the procedure that increases it lowers test error. If it is close to the number of samples, such a change can either raise or lower test error.

Where the threshold lies for a given architecture, optimizer and dataset, and how the curve changes once features are learned and not fixed, are open.

## Check your understanding

> [!question]- Why can adding training data make test error worse?
> The interpolation threshold sits where the model can just fit the data, so it moves to larger models as data is added. A model of fixed size that was comfortably past the threshold can find itself at the peak once the dataset has grown.

> [!question]- In the isotropic formula, why is there no first descent?
> Because the model is correctly specified at every size. With no approximation error to reduce, the risk below the threshold is pure variance, $\sigma^2 \gamma / (1 - \gamma)$, which only increases. A first descent requires that small models be unable to represent the target.

> [!question]- Ridge regression with a well-chosen penalty shows no peak. What, then, does double descent tell us?
> The peak is specific to interpolation without regularization, so it says little about a tuned model. What tuning does not remove is the observation that motivated the name: past the threshold, growing the model need not hurt, contrary to the classical expectation.

## See also

- [[Benign overfitting]], for when interpolating noise is harmless.
- [[Effective ridge regularization]], for how extra parameters regularize.
- [[Jamming transition in neural networks]], for the interpolation threshold viewed as a constraint-satisfaction transition.
- [[Kernel regression learning curves]], for test error as a function of sample size in kernel models.
