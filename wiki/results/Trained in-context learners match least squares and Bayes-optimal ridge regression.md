---
type: result
summary: On noiseless linear regression a trained in-context learner agrees with ordinary least squares, and on noisy data it agrees with the ridge predictor whose penalty minimizes Bayes risk.
rigor: empirical
provenance: published
source: "[[akyurek2023what]]"
locator: "Section 4.3 and Figures 1 and 2"
uses: ["[[In-context learning (definition)]]", "[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

A 16-layer transformer with 512 hidden units and 4 attention heads is trained for 500,000 steps on prompts of 40 examples from 8-dimensional linear functions with Gaussian weights and Gaussian inputs.

On noiseless prompts, the squared difference between its predictions and those of ordinary least squares is below $0.01$, and so is the distance between the weight vectors implied by the two predictors; the same distances to the other predictors tested, including nearest neighbours, are larger. When the problem is underdetermined, ordinary least squares is the [[minimum-norm least squares estimator]], so the learner agrees with that predictor too.

When the outputs carry Gaussian noise of variance $\sigma^2$ and the weight vectors have prior variance $\tau^2$, the ridge penalty that best explains the learner is

$$\lambda = \frac{\sigma^2}{\tau^2},$$

which is the penalty of the predictor that minimizes Bayes risk, at every noise level and prior variance tested.

```quote
As can be seen, there are clear differences in fit to predictors: for almost any number of examples, normalized SPD and ILWD are small between the transformer and OLS predictor (with squared error less than 0.01), while other predictors (especially nearest neighbors) agree considerably less well. [...] For all values of $\sigma^{2},\tau^{2}$, the ridge parameter that gives the best fit to the transformer behavior is also the one that minimizes Bayes risk.
```

> [!notation]
> - $\tau^2$ — the prior variance of the coefficient vector of the linear function.

## Method

Empirical. [[akyurek2023what]] measure the squared prediction difference and the difference between implied weight vectors, both averaged over datasets and query inputs (their Section 4.1). The experimental setup is in Section 4.2; the fits are Figures 1 and 2.

## Remarks

- Agreement in predictions and in implied weights is behavioural. The paper measures a match by prediction and says in-context learning "does not necessarily involve minimum-risk prediction", so a match in prediction is not a claim that the learner computes the matched solution.
- The paper also probes the hidden states: the moment vector $X^\top y$ becomes decodable around layer 7 and the least squares weight vector around layer 12, both nonlinearly (Section 5).
